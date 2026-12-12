import { createApp, ref, onBeforeUnmount } from 'vue/dist/vue.esm-bundler.js';
import { parseCompanionLine, formatAudioResult } from '../features/device/protocol.js';
import '../assets/style.css';
import {quotePools,readSwapAllowance,swapCall,V3_SEPOLIA} from '../features/ethereum/uniswap.js';
import {probeHoneypot,HONEYPOT_FIXTURE} from '../features/ethereum/honeypot.js';
import {guardianExamples} from '../features/ethereum/guardian-fixtures.js';
import {createPublicClient,http,formatUnits,parseUnits,maxUint256} from 'viem';
import {createRegistry} from '../features/ethereum/contract-registry.js';
import {loadContracts,saveContract,removeContract} from '../features/ethereum/contract-storage.js';
import {discoverToken} from '../features/ethereum/token-discovery.js';
import { prepareTransfer, verifySigned, broadcastTransfer } from '../features/ethereum/transfer.js';
import { contactKey, contact, review, speakReview } from '../features/contacts/contacts.js';
import { networks, parseAddress, getBalance } from '../features/ethereum/ethereum.js';

createApp({
  setup() {
    const guardianCases=guardianExamples();
    const guardianSelected=ref(0);
    const honeyResult=ref(null), honeyBusy=ref(false), honeyError=ref('');
    async function runHoneyProbe(){
      if(honeyBusy.value)return;
      honeyBusy.value=true;honeyResult.value=null;honeyError.value='';
      try{
        const client=createPublicClient({transport:http(networks.sepolia.rpc,{timeout:15000,retryCount:0})});
        honeyResult.value=await probeHoneypot(client);
      }catch(e){honeyError.value='Probe inconclusive: '+(e.shortMessage||e.message);}
      finally{honeyBusy.value=false;}
    }
    const debugEnabled = import.meta.env.DEV;
    const debugLog = ref('');
    function debug(event, detail='') {
      if (!debugEnabled) return;
      debugLog.value=(debugLog.value+new Date().toISOString()+' '+event+' '+detail+'\n').slice(-24000);
    }
    const connected = ref(false);
    const appActive = ref(false);
    let appPoll, appPending = false, appDeadline = 0;
    function stopAppPoll(){ clearInterval(appPoll); appPending=false; appActive.value=false; }
    async function pollApp(){
      if(!connected.value || busy.value || ['preparing','awaiting'].includes(txState.value)) return;
      if(appPending && Date.now()<appDeadline) return;
      if(appPending) appActive.value=false;
      appPending=true; appDeadline=Date.now()+4000;
      try { await sendLine('eth app status'); } catch { appPending=false; appActive.value=false; }
    }
    const network = ref('sepolia');
    const rpc = ref(networks.sepolia.rpc);
    const address = ref('');
    const balance = ref('');
    const walletError = ref('');
    const balanceBusy = ref(false);
    const contacts = ref([]);
    const contactName = ref('');
    const contactAddress = ref('');
    const recipient = ref('');
    const amount = ref('');
    const asset=ref('');
    const operation=ref('transfer');
    const draft = ref(null);
    const reviewStep = ref(0);
    const contactError = ref('');
    const speechStatus = ref('');
    try {
      const stored = JSON.parse(localStorage.getItem(contactKey) || '[]');
      contacts.value = stored.map(c=>contact(c.chainId,c.name,c.address));
    } catch { contactError.value = 'Saved contacts unavailable or invalid'; }
    const txNonce=ref(null), nonceOverride=ref('');
    const txState=ref('idle'), txMessage=ref(''), txHash=ref('');
    let prepared=null, signed=null, txEpoch=0, signingTimer, reviewTimer;
    function expireReview(message) { resetTransfer(); busy.value=false; reviewStep.value=0; txState.value='expired'; txMessage.value=message; }
    function resetTransfer() {
      txEpoch++; clearTimeout(signingTimer); clearTimeout(reviewTimer); prepared=null; signed=null; txNonce.value=null;
      txState.value='idle'; txMessage.value=''; txHash.value='';
    }
    async function requestSigning() {
      if (!connected.value || !appActive.value || appPending || !address.value || reviewStep.value!==3 || txState.value!=='idle') return;
      clearTimeout(reviewTimer);
      const epoch=++txEpoch;
      debug('sign.prepare', 'chain='+networks[network.value].chainId);
      txState.value='preparing'; busy.value=true;
      try {
        if(draft.value?.swap && Date.now()>draft.value.expires)throw new Error('Swap quote expired; refresh quote');
        const p=await prepareTransfer(networks[network.value],rpc.value,address.value,draft.value,nonceOverride.value);
        if(epoch!==txEpoch || !connected.value) return;
        if(!appActive.value) throw new Error('Please open Ethereum on BaoBAB');
        prepared=p; txNonce.value=String(p.tx.nonce); txState.value='awaiting';
        debug('sign.request', 'wire='+p.wire+' nonce='+p.tx.nonce+' gas='+p.tx.gas+' value='+p.tx.value+' maxFee='+p.tx.maxFeePerGas);
        txMessage.value='Review all fields on BaoBAB, then hold UL + UR.';
        signingTimer=setTimeout(()=>{if(epoch===txEpoch){expireReview('Signing timed out. Cancel active device review before refreshing.');}}, 510000);
        await sendLine('eth sign '+p.wire+':'+wireCrc32(p.wire));
      } catch(e) { if(epoch===txEpoch){debug('sign.error',String(e.message).replace(/https?:\/\/\S+/g,'[RPC URL]'));resetTransfer();busy.value=false;txMessage.value=e.message;} }
    }
    async function acceptSigned(raw) {
      debug('sign.received', 'state='+txState.value+' length='+raw.length);
      if(txState.value!=='awaiting'||!prepared) {debug('sign.ignored','No active request');return;}
      const epoch=txEpoch;
      try {
        const hash=await verifySigned(prepared,raw);
        if(epoch!==txEpoch) return;
        debug('sign.verified',hash);
        signed=raw; txHash.value=hash; txState.value='signed'; clearTimeout(signingTimer); busy.value=false;
        txMessage.value='Signature verified. Broadcasting…';
        void broadcast();
      } catch(e) {if(epoch===txEpoch){debug('sign.error',String(e.message).replace(/https?:\/\/\S+/g,'[RPC URL]'));resetTransfer();busy.value=false;txMessage.value=e.message;}}
    }
    async function broadcast() {
      if(!['signed','retry','uncertain'].includes(txState.value)||!prepared||!signed) return;
      const epoch=txEpoch, p=prepared, raw=signed;
      txState.value='broadcasting';
      debug('broadcast.start',txHash.value);
      try {
        if (navigator.onLine === false) {
          txState.value='retry'; txMessage.value='No internet connection. Signed transaction retained; reconnect and retry broadcast.';
          return;
        }
        // Check the exact signed hash before resubmitting after an uncertain result.
        const existing=await p.client.getTransactionReceipt({hash:txHash.value}).catch(()=>null);
        if(epoch!==txEpoch) return;
        if(existing) { txState.value='complete'; txMessage.value=existing.status==='success'?'Confirmed on chain':'Transaction reverted'; return; }
        const pending=await p.client.getTransaction({hash:txHash.value}).catch(()=>null);
        if(epoch!==txEpoch) return;
        const hash=pending ? txHash.value : await broadcastTransfer(p,raw);
        if(epoch!==txEpoch) return;
        debug('broadcast.submitted',hash);
        txHash.value=hash; txState.value='submitted'; txMessage.value='Submitted; waiting for confirmation.';
        const receipt=await p.client.waitForTransactionReceipt({hash,timeout:120000});
        if(epoch===txEpoch){debug('receipt',receipt.status);txState.value='complete';txMessage.value=receipt.status==='success'?'Confirmed on chain':'Transaction reverted';}
      } catch(e) {if(epoch===txEpoch){debug('broadcast.error',String(e.shortMessage||e.message).replace(/https?:\/\/\S+/g,'[RPC URL]'));txState.value='uncertain';txMessage.value='Submission or confirmation unavailable. Retry checks the same transaction hash and uses the same signed bytes; do not create a replacement transfer blindly.';}}
    }
    function clearReview() { resetTransfer(); busy.value=false; draft.value=null; reviewStep.value=0; speechStatus.value=''; globalThis.speechSynthesis?.cancel(); }
    function saveContacts(next) {
      localStorage.setItem(contactKey,JSON.stringify(next)); contacts.value=next; clearReview();
    }
    function addContact() {
      try {
        const item=contact(networks[network.value].chainId,contactName.value,contactAddress.value);
        if (contacts.value.some(c=>c.chainId===item.chainId && c.address.toLowerCase()===item.address.toLowerCase())) throw new Error('Address already saved; remove old contact explicitly first');
        saveContacts([...contacts.value,item]); contactName.value=''; contactAddress.value=''; contactError.value='';
      } catch(e) { contactError.value=e.message; }
    }
    function removeContact(item) {
      try { saveContacts(contacts.value.filter(c=>c.chainId!==item.chainId || c.address.toLowerCase()!==item.address.toLowerCase())); contactError.value=''; }
      catch(e) { contactError.value=e.message; }
    }
    const swapAmount=ref('1'), swapBps=ref(100), swapQuote=ref(null), swapAllowance=ref(null), swapError=ref(''), swapBusy=ref(false);
    const USDC='0x1c7D4B196Cb0C7B01d743Fbc6116a902379C7238', WETH='0xfFf9976782d46CC05630D1f6eBAb18b2324d6B14';
    let swapContext=null;
    async function refreshSwap(){
      if(busy.value||swapBusy.value||network.value!=='sepolia'||!address.value)return;
      swapBusy.value=true;swapQuote.value=null;swapError.value='';swapContext=null;
      try{
        const context={rpc:rpc.value,address:address.value,amount:swapAmount.value,bps:Number(swapBps.value)};
        if(!/^\d+(\.\d{1,6})?$/.test(context.amount))throw new Error('Invalid USDC amount');
        const url=new URL(context.rpc);
        if(url.protocol!=='https:'||url.username||url.password)throw new Error('HTTPS RPC required');
        const client=createPublicClient({transport:http(url.href,{timeout:15000,retryCount:0})});
        const units=parseUnits(context.amount,6);
        const q=await quotePools(client,USDC,WETH,units,context.bps);
        const allowance=await readSwapAllowance(client,USDC,context.address);
        swapContext={...context,expires:Date.now()+60000};
        swapQuote.value=q;swapAllowance.value=allowance;
      }catch(e){swapError.value=e.shortMessage||e.message;}
      finally{swapBusy.value=false;}
    }
    function stageSwap(mode){
      try{
        if(busy.value||!connected.value||!swapContext||!swapQuote.value||network.value!=='sepolia'||rpc.value!==swapContext.rpc||address.value!==swapContext.address||swapAmount.value!==swapContext.amount||Number(swapBps.value)!==swapContext.bps||Date.now()>swapContext.expires)throw new Error('Refresh swap quote first');
        if(!['idle','complete','expired'].includes(txState.value))throw new Error('Resolve current transaction first');
        const q=swapQuote.value;
        if(mode!=='swap'){
          asset.value=USDC;operation.value=mode;recipient.value=V3_SEPOLIA.router;amount.value=swapAmount.value;nonceOverride.value='';prepareReview();return;
        }
        if(swapAllowance.value<q.amountIn)throw new Error('Approve spending first, then refresh quote');
        clearReview();nonceOverride.value='';
        const call=swapCall(q,address.value);
        draft.value=Object.freeze({chainId:11155111,address:address.value,amount:swapAmount.value,name:'Own wallet',swap:call,expires:swapContext.expires,speech:'Swap '+swapAmount.value+' USDC for at least '+formatUnits(q.quotes[0].minimumOut,18)+' WETH using Uniswap V3. Verify all fields on BaoBAB.'});
        reviewStep.value=1;replayReview();
      }catch(e){swapError.value=e.message;}
    }
    function prepareReview() {
      clearReview(); contactError.value='';
      try {
        const token=asset.value?createRegistry({user:customContracts.value}).lookup(networks[network.value].chainId,asset.value):null;
        if(asset.value&&!token)throw new Error('Selected token unavailable');
        if(operation.value==='transfer'){
          draft.value=review(contacts.value,networks[network.value].chainId,recipient.value.trim(),amount.value.trim(),token);
        }else{
          if(!token)throw new Error('Select an ERC20 token');
          const unlimited=operation.value==='unlimited', revoke=operation.value==='revoke';
          const base=review(contacts.value,networks[network.value].chainId,recipient.value.trim(),unlimited||revoke?'1':amount.value.trim(),token);
          const units=unlimited?maxUint256:revoke?0n:parseUnits(base.amount,token.decimals);
          draft.value=Object.freeze({...base,approval:Object.freeze({amount:units}),speech:unlimited?'Warning. Unlimited spending permission for token '+token.symbol+'. Current and future balances may be spent by '+base.address+'. Two physical confirmations required.':revoke?'Revoke spending permission for '+token.symbol+' from '+base.address:'Allow '+base.address+' to spend up to '+base.amount+' '+token.symbol+'. This is not a transfer.'});
        }
        reviewStep.value=1; replayReview();
      } catch(e) { contactError.value=e.message; }
    }
    function replayReview() {
      if (!draft.value) return;
      try { speechStatus.value=speakReview(draft.value)?'Local speech requested':'Local voice unavailable; read the warning below'; }
      catch { speechStatus.value='Speech unavailable; read the warning below'; }
    }
    function readRecipientOut() {
      if (!draft.value) return;
      const synth=globalThis.speechSynthesis;
      const voice=synth?.getVoices().find(v=>v.localService && /^en(?:-|$)/i.test(v.lang));
      if (!voice) {speechStatus.value='Local voice unavailable';return;}
      const chars=draft.value.address.slice(2).toLowerCase().match(/.{1,4}/g);
      synth.cancel();
      const utterance=new SpeechSynthesisUtterance('Recipient address. Zero X. '+chars.map(g=>g.split('').join(' ')).join('. '));
      utterance.voice=voice; utterance.rate=0.8; synth.speak(utterance);
    }
    function confirmReview() {
      if (!draft.value) return;
      if (reviewStep.value===1 && !draft.value.name) { reviewStep.value=2; return; }
      if (reviewStep.value===1 || reviewStep.value===2) { reviewStep.value=3; clearTimeout(reviewTimer); reviewTimer=setTimeout(()=>{if(txState.value==='idle')expireReview('Review expired. Refresh transaction.');},120000); }
    }
    const customContracts=ref([]), contractAddress=ref(''), contractResult=ref(null), contractError=ref(''), contractBusy=ref(false);
    let contractEpoch=0;
    try {customContracts.value=loadContracts();} catch(e){contractError.value=e.message;}
    function registryEntries(){return createRegistry({user:customContracts.value}).list(networks[network.value].chainId);}
    function invalidateContract(){contractEpoch++;contractResult.value=null;contractBusy.value=false;contractError.value='';}
    async function inspectToken(target=contractAddress.value){
      invalidateContract();
      const epoch=contractEpoch;
      contractBusy.value=true;
      try{
        const url=new URL(rpc.value);
        if(url.username||url.password||!(url.protocol==='https:'||(url.protocol==='http:'&&['localhost','127.0.0.1','[::1]'].includes(url.hostname))))throw new Error('Invalid RPC URL');
        const chainId=networks[network.value].chainId;
        const client=createPublicClient({transport:http(url.href,{timeout:15000,retryCount:0})});
        const result=await discoverToken(client,chainId,target.trim(),address.value);
        if(epoch!==contractEpoch)return;
        const known=createRegistry({user:customContracts.value}).lookup(chainId,result.metadata.address);
        contractResult.value={...result,known,displayBalance:formatUnits(result.balance,known?.decimals??result.metadata.decimals),metadataMismatch:!!known&&known.decimals!==result.metadata.decimals};
      }catch(e){if(epoch===contractEpoch)contractError.value=e.shortMessage||e.message;}
      finally{if(epoch===contractEpoch)contractBusy.value=false;}
    }
    function saveDiscovered(){try{if(contractResult.value&&!contractResult.value.known){customContracts.value=saveContract(contractResult.value.metadata);invalidateContract();}}catch(e){contractError.value=e.message;}}
    function deleteContract(item){try{if(asset.value.toLowerCase()===item.address.toLowerCase()){asset.value='';clearReview();}customContracts.value=removeContract(item.chainId,item.address);invalidateContract();}catch(e){contractError.value=e.message;}}
    let requestEpoch = 0;
    function invalidateBalance() { invalidateContract(); requestEpoch++; balance.value = ''; walletError.value = ''; balanceBusy.value = false; }
    function changeNetwork() { operation.value='transfer'; asset.value=''; clearReview(); recipient.value=''; rpc.value = networks[network.value].rpc; invalidateBalance(); }
    function resetRpc() { clearReview(); rpc.value = networks[network.value].rpc; invalidateBalance(); }
    async function refreshBalance() {
      invalidateBalance();
      const epoch = requestEpoch;
      balanceBusy.value = true;
      try {
        const value = await getBalance(networks[network.value], rpc.value, address.value);
        if (epoch === requestEpoch) balance.value = value;
      } catch (error) {
        if (epoch === requestEpoch) walletError.value = 'Balance unavailable. Check RPC URL, network and browser CORS support.';
      } finally { if (epoch === requestEpoch) balanceBusy.value = false; }
    }
    async function readAddress() {
      if(!appActive.value || appPending || busy.value) return;
      address.value = ''; invalidateBalance();
      await sendLine('eth wallet address');
    }
    const log = ref('');
    const command = ref('');
    const busy = ref(false);
    const audioState = ref('idle');
    const audioPrompt = ref('');
    const audioResult = ref('');
    const protocolVersion = ref('not negotiated');
    const browserSupported = 'serial' in navigator;
    let port, reader, writer, reading, audioContext, activeAudioId = null;
    let decoder = new TextDecoder();
    let lineBuffer = '';

    function append(value) {
      log.value = (log.value + value).slice(-100000);
    }

    async function unlockAudio() {
      const AudioContextClass = window.AudioContext || window.webkitAudioContext;
      if (!AudioContextClass) throw new Error('Web Audio is unavailable in this browser');
      if (!audioContext) audioContext = new AudioContextClass();
      if (audioContext.state === 'suspended') await audioContext.resume();
      // A silent, short buffer unlocks audio after the explicit Connect gesture.
      const buffer = audioContext.createBuffer(1, 1, audioContext.sampleRate);
      const source = audioContext.createBufferSource();
      source.buffer = buffer;
      source.connect(audioContext.destination);
      source.start();
    }

    function playBirdsong() {
      if (!audioContext || audioContext.state !== 'running') throw new Error('Audio is not unlocked; disconnect and reconnect, then allow audio');
      const now = audioContext.currentTime;
      const master = audioContext.createGain();
      master.gain.setValueAtTime(0.0001, now);
      master.gain.exponentialRampToValueAtTime(0.18, now + 0.04);
      master.gain.setValueAtTime(0.18, now + 3.3);
      master.gain.exponentialRampToValueAtTime(0.0001, now + 3.7);
      master.connect(audioContext.destination);

      // Original synthesized bird-call sequence. No external service or media fetch.
      const chirps = [
        [0.12, 1850, 2750, 0.15], [0.42, 2450, 1750, 0.12],
        [0.82, 2100, 3100, 0.17], [1.18, 2850, 2200, 0.12],
        [1.72, 1650, 2500, 0.18], [2.08, 2500, 3300, 0.12],
        [2.52, 2250, 1650, 0.16], [2.92, 1900, 2850, 0.18]
      ];
      for (const [offset, startHz, endHz, duration] of chirps) {
        const osc = audioContext.createOscillator();
        const env = audioContext.createGain();
        const start = now + offset;
        osc.type = 'sine';
        osc.frequency.setValueAtTime(startHz, start);
        osc.frequency.exponentialRampToValueAtTime(endHz, start + duration);
        env.gain.setValueAtTime(0.0001, start);
        env.gain.exponentialRampToValueAtTime(0.65, start + 0.012);
        env.gain.exponentialRampToValueAtTime(0.0001, start + duration);
        osc.connect(env);
        env.connect(master);
        osc.start(start);
        osc.stop(start + duration + 0.02);
      }
      return new Promise(resolve => setTimeout(resolve, 3900));
    }

    async function sendLine(line) {
      if (!writer || !connected.value) throw new Error('Serial device is not connected');
      const bytes=new TextEncoder().encode(line+'\r');
      if(!line.startsWith('eth sign ')){await writer.write(bytes);return;}
      const activeWriter=writer;
      debug('serial.paced','8 bytes per 40 ms');
      for(let offset=0;offset<bytes.length;offset+=8){
        if(writer!==activeWriter||!connected.value||txState.value!=='awaiting')throw new Error('Signing upload interrupted');
        await activeWriter.write(bytes.slice(offset,offset+8));
        if(offset+8<bytes.length)await new Promise(resolve=>setTimeout(resolve,40));
      }
    }

    async function handleLine(line) {
      const app = /BAOBAB\/1 APP (INACTIVE|ETHEREUM)\s*$/.exec(line);
      if(app){ appPending=false; appActive.value=app[1]==='ETHEREUM'; return; }
      const match=line.match(/BAOBAB\/1 TX_SIGNED (0x[0-9a-fA-F]+)(?:\s|$)/);
      if(match) { await acceptSigned(match[1]); return; }
      if(txState.value==='awaiting' && /BAOBAB\/1 TX_FAILED|ERR transaction|ERR invalid transaction request|ERR invalid hex/.test(line)) { debug('sign.rejected',line); expireReview('Device rejected or expired. Refresh transaction.'); }
      if(debugEnabled && /TX_OK|TX_FAILED|TX_SIGNED/.test(line)) debug('serial.transaction',line.includes('TX_SIGNED')?'signed marker not matched':line.includes('TX_OK')?'TX_OK':'TX_FAILED');
      const found = parseAddress(line);
      if (found && found !== address.value) { clearReview(); address.value = found; invalidateBalance(); }
      const event = parseCompanionLine(line);
      if (!event) return;
      if (event.type === 'hello') {
        protocolVersion.value = event.version;
        append('\n[companion] protocol ' + event.version + ' ready\n');
      } else if (event.type === 'audio-expired') {
        if (activeAudioId === event.id) {
          activeAudioId = null;
          audioState.value = 'error';
          audioPrompt.value = 'The device audio request expired. Start the test again.';
          append('\n[companion] audio request ' + event.id + ' expired\n');
        }
      } else if (event.type === 'audio-play') {
        if (activeAudioId) {
          append('\n[companion] ignored overlapping audio request\n');
          return;
        }
        activeAudioId = event.id;
        audioPrompt.value = 'BaoBaB requested the client birdsong test.';
        audioResult.value = '';
        audioState.value = 'playing';
        append('\n[companion] playing synthesized birdsong for request ' + event.id + '\n');
        try {
          await playBirdsong();
          audioState.value = 'confirm';
        } catch (error) {
          audioState.value = 'error';
          audioPrompt.value = String(error);
          append('\n[audio] ' + error + '\n');
          if (connected.value) await sendLine(formatAudioResult(event.id, 'INCONCLUSIVE')).catch(() => {});
          activeAudioId = null;
        }
      }
    }

    async function connect() {
      if (!browserSupported) throw new Error('Web Serial requires desktop Chrome or Edge on localhost/HTTPS');
      await unlockAudio();
      port = await navigator.serial.requestPort();
      await port.open({ baudRate: 1000000 });
      writer = port.writable.getWriter();
      reader = port.readable.getReader();
      address.value = ''; invalidateBalance();
      connected.value = true;
      stopAppPoll();
      appPoll=setInterval(()=>void pollApp(),2500);
      audioState.value = 'idle';
      append('\n[serial] connected\n');
      reading = (async () => {
        try {
          while (true) {
            const { value, done } = await reader.read();
            if (done) break;
            const chunk = decoder.decode(value, { stream: true });
            append(chunk);
            lineBuffer += chunk;
            let index;
            while ((index = lineBuffer.indexOf('\n')) >= 0) {
              const line = lineBuffer.slice(0, index).replace(/\r$/, '');
              lineBuffer = lineBuffer.slice(index + 1);
              await handleLine(line);
            }
            if (lineBuffer.length > 4096) lineBuffer = lineBuffer.slice(-2048);
          }
        } catch (error) {
          append('\n[serial] ' + error + '\n');
        } finally {
          connected.value = false; stopAppPoll();
          if(['preparing','awaiting'].includes(txState.value)) clearReview();
          activeAudioId = null;
          audioState.value = 'idle';
        }
      })();
    }

    async function confirmAudio(heard) {
      if (!activeAudioId) return;
      const status = heard ? 'PASS' : 'FAIL';
      const line = formatAudioResult(activeAudioId, status);
      await sendLine(line);
      audioResult.value = status;
      audioState.value = 'complete';
      append('\n[companion] ' + line + '\n');
      activeAudioId = null;
    }

    async function disconnect() {
      connected.value = false; stopAppPoll();
      activeAudioId = null;
      audioState.value = 'idle';
      await reader?.cancel();
      await reading;
      reader?.releaseLock();
      writer?.releaseLock();
      await port?.close();
      port = reader = writer = null;
      append('\n[serial] disconnected\n');
    }

    async function submit() {
      if (busy.value || !command.value.trim()) return;
      await sendLine(command.value.trim());
      command.value = '';
    }

    function save() {
      const url = URL.createObjectURL(new Blob([log.value], { type: 'text/plain' }));
      const link = document.createElement('a');
      link.href = url;
      link.download = 'baobab-session.log';
      link.click();
      URL.revokeObjectURL(url);
    }

    async function safe(fn) {
      try { await fn(); } catch (error) { append('\n[error] ' + error + '\n'); }
    }

    onBeforeUnmount(() => {
      stopAppPoll();
      reader?.cancel().catch(() => {});
      audioContext?.close().catch(() => {});
    });

    return {
      swapAmount,swapBps,swapQuote,swapAllowance,swapError,swapBusy,refreshSwap,stageSwap,formatUnits,
      contractAddress, contractResult, contractError, contractBusy, registryEntries, inspectToken, invalidateContract, saveDiscovered, deleteContract,
      guardianCases, guardianSelected, honeyResult, honeyBusy, honeyError, runHoneyProbe, HONEYPOT_FIXTURE,
      connected, appActive, log, command, busy, audioState, audioPrompt, audioResult,
      debugEnabled, debugLog, clearDebug:()=>{debugLog.value='';},
      nonceOverride, txNonce, txState, txMessage, txHash, requestSigning, broadcast,
      contacts, contactName, contactAddress, recipient, amount, asset, operation, draft, reviewStep, contactError, speechStatus, addContact, removeContact, clearReview, prepareReview, replayReview, confirmReview, readRecipientOut,
      protocolVersion, browserSupported, networks, network, rpc, address, balance, walletError, balanceBusy,
      changeNetwork, resetRpc, invalidateBalance, refreshBalance, readAddress: () => safe(readAddress),
      connect: () => safe(connect), disconnect: () => safe(disconnect),
      submit: () => safe(submit), confirmAudio: heard => safe(() => confirmAudio(heard)), save
    };
  },
  template: `
    <main class="shell">
      <header><div><p class="eyebrow">BAOCHIP · DEVICE COMPANION</p><h1>BaoBaB Lab</h1><p class="muted">A local browser companion. No desktop service or account required.</p></div><span class="status" :class="{online:connected}">{{connected?'Connected':'Disconnected'}}</span></header>
      <section class="panel connection">
        <div><strong>USB serial</strong><p class="muted">{{browserSupported?'Desktop Chrome or Edge · 1,000,000 baud':'Web Serial is not supported in this browser'}}</p></div>
        <div class="actions"><button @click="connect" :disabled="connected||!browserSupported">Connect device</button><button class="secondary" @click="disconnect" :disabled="!connected">Disconnect</button></div>
        <p role="status">{{!connected ? "Please connect your BaoBAB device." : !appActive ? "Please open the Ethereum app on your BaoBAB." : "Ethereum app active."}}</p>
        <p class="muted small">Protocol: {{protocolVersion}} · Audio is unlocked by the Connect gesture.</p>
      </section>
      <section class="panel">
        <p class="eyebrow">ETHEREUM · READ ONLY</p><h2>Wallet</h2>
        <label>Network <select v-model="network" @change="changeNetwork"><option v-for="(item,key) in networks" :key="key" :value="key">{{item.name}}</option></select></label>
        <p class="muted small">Chain ID: {{networks[network].chainId}} · Network selection applies to browser balance only.</p>
        <label>RPC URL <input v-model="rpc" @input="invalidateBalance();clearReview()" type="url" autocomplete="off" spellcheck="false"></label>
        <div class="actions"><button class="secondary" @click="resetRpc">Reset default RPC</button><button @click="readAddress" :disabled="!connected||!appActive">Read device address</button></div>
        <p class="muted">Public wallet address</p><p style="overflow-wrap:anywhere">{{address || 'Read address from BaoBAB'}}</p>
        <h2>{{balance === '' ? '—' : balance}} ETH</h2>
        <button @click="refreshBalance" :disabled="!address||balanceBusy">{{balanceBusy?'Loading…':'Refresh balance'}}</button>
        <p v-if="walletError" role="alert">{{walletError}}</p>
        <p class="muted small">RPC provider receives your public address. Verify receiving address on device. No signing or seed export.</p>
      </section>
      <section class="panel">
        <p class="eyebrow">CONTRACT ADDRESS BOOK</p><h2>Contracts and token balances</h2>
        <p class="muted">Identity sources are not safety guarantees. Token signing requires the updated firmware. Use testnet funds only.</p>
        <div v-for="item in registryEntries()" :key="item.address">
          <strong>{{item.name}} · {{item.symbol}}</strong> <span>{{item.source}}</span>
          <p style="overflow-wrap:anywhere">{{item.address}}</p>
          <button @click="inspectToken(item.address)" :disabled="!address||contractBusy">Read token balance</button>
          <button v-if="item.source==='user'" class="secondary" @click="deleteContract(item)">Remove</button>
        </div>
        <form @submit.prevent="inspectToken()"><input v-model="contractAddress" @input="invalidateContract" placeholder="Custom token contract 0x..." required><button :disabled="!address||contractBusy">Discover token</button></form>
        <p v-if="contractError" role="alert">{{contractError}}</p>
        <div v-if="contractResult">
          <strong>{{contractResult.known?.name || contractResult.metadata.name}}</strong>
          <p>{{contractResult.displayBalance}} {{contractResult.known?.symbol || contractResult.metadata.symbol}}</p>
          <p>Identity: {{contractResult.known?.source || 'Unverified on-chain metadata'}}</p>
          <p v-if="contractResult.metadataMismatch" role="alert">Warning: reported decimals differ from saved registry.</p>
          <p style="overflow-wrap:anywhere">{{contractResult.metadata.address}}</p>
          <button v-if="!contractResult.known" @click="saveDiscovered">Save custom contract</button>
        </div>
      </section>
      <section class="panel" v-if="network==='sepolia'">
        <p class="eyebrow">UNISWAP V3 · SEPOLIA</p><h2>Swap USDC to WETH</h2>
        <label>USDC amount <input v-model="swapAmount" inputmode="decimal" :disabled="busy||swapBusy"></label>
        <label>Slippage (basis points) <input v-model.number="swapBps" type="number" min="0" max="500" :disabled="busy||swapBusy"></label>
        <button @click="refreshSwap" :disabled="!address||busy||swapBusy">Refresh quote and allowance</button>
        <p v-if="swapError" role="alert">{{swapError}}</p>
        <div v-if="swapQuote">
          <p>Expected: {{formatUnits(swapQuote.quotes[0].amountOut,18)}} WETH</p>
          <p>Minimum: {{formatUnits(swapQuote.quotes[0].minimumOut,18)}} WETH</p>
          <p>Pool fee: {{swapQuote.quotes[0].fee/10000}}% · Allowance: {{formatUnits(swapAllowance,6)}} USDC</p>
          <button @click="stageSwap('exact')" :disabled="busy||!connected||!appActive">Review exact approval</button>
          <button @click="stageSwap('unlimited')" :disabled="busy||!connected||!appActive">Review unlimited approval</button>
          <button class="secondary" @click="stageSwap('revoke')" :disabled="busy||!connected||!appActive||swapAllowance===0n">Revoke router allowance</button>
          <button @click="stageSwap('swap')" :disabled="busy||!connected||!appActive||swapAllowance<swapQuote.amountIn">Review swap</button>
          <p>Continue in the transaction review below. Refresh quote after approval confirmation. Quotes expire after 60 seconds.</p>
        </div>
      </section>
      <section class="panel">
        <p class="eyebrow">LOCAL ADDRESS BOOK</p><h2>Contacts</h2>
        <p class="muted">Contacts are stored in this browser, separately for each network. Verify addresses independently before saving.</p>
        <form @submit.prevent="addContact"><input v-model="contactName" placeholder="Name" maxlength="48" required><input v-model="contactAddress" placeholder="0x recipient address" required><button>Save contact</button></form>
        <div v-for="item in contacts.filter(c=>c.chainId===networks[network].chainId)" :key="item.address" style="margin-top:12px">
          <strong>{{item.name}}</strong><p style="overflow-wrap:anywhere">{{item.address}}</p>
          <div class="actions"><button class="secondary" @click="recipient=item.address;clearReview()">Use recipient</button><button class="secondary" @click="removeContact(item)">Remove</button></div>
        </div>
        <h2>Prepare transfer (experimental)</h2>
        <label>{{operation==='transfer'?'Recipient':'Spender'}} <input v-model="recipient" @input="clearReview" placeholder="0x address"></label>
        <label>Asset <select v-model="asset" @change="operation='transfer';clearReview()" :disabled="busy"><option value="">ETH</option><option v-for="item in registryEntries().filter(c=>c.kind==='erc20')" :key="item.address" :value="item.address">{{item.symbol}} · {{item.source}} · {{item.address}}</option></select></label>
        <label>Operation <select v-model="operation" @change="clearReview" :disabled="busy"><option value="transfer">Transfer</option><option v-if="asset" value="exact">Approve exact amount</option><option v-if="asset" value="unlimited">Approve unlimited</option><option v-if="asset" value="revoke">Revoke allowance</option></select></label><p v-if="operation==='unlimited'" role="alert">Unlimited approval can expose current and future token balances. Two separate hardware holds required.</p>
        <label v-if="operation!=='unlimited' && operation!=='revoke'">Amount <input v-model="amount" @input="clearReview" inputmode="decimal" placeholder="1"></label>
        <label>Nonce (optional override)<input v-model="nonceOverride" @input="clearReview" inputmode="numeric" placeholder="Automatic (pending nonce)"></label><p class="muted small">Manual nonce may replace a pending transaction or delay execution. Leave blank for automatic selection.</p><button @click="prepareReview">Review transfer</button>
        <p v-if="contactError" role="alert">{{contactError}}</p>
        <div v-if="draft" style="margin-top:16px">
          <strong>{{draft.name ? 'Saved contact: '+draft.name : 'WARNING: Unknown recipient'}}</strong>
          <p>{{draft.speech}}</p><p v-if="draft.token" style="overflow-wrap:anywhere">Token contract: {{draft.token.address}} · {{draft.token.source}}</p><p style="overflow-wrap:anywhere">{{draft.address}}</p>
          <p class="muted">{{speechStatus}}</p>
          <button class="secondary" @click="replayReview">Replay audio</button>
          <button class="secondary" @click="readRecipientOut">Read address out</button>
          <p v-if="reviewStep===2">Double-check the entire recipient address. Confirm again only if correct.</p>
          <div class="actions"><button v-if="reviewStep>0 && reviewStep<3" @click="confirmReview">{{reviewStep===2?'Confirm unknown recipient again':'Confirm review'}}</button><button class="secondary" @click="clearReview">Cancel</button></div>
          <div v-if="txState==='expired'"><p role="alert">{{txMessage}}</p><button @click="prepareReview">Refresh transaction</button></div>
          <div v-if="reviewStep===3">
            <button v-if="txState==='idle'" @click="requestSigning" :disabled="!connected||!address">Request hardware signature</button>
            <button v-if="['retry','uncertain'].includes(txState)" @click="broadcast">Retry broadcast / check status</button>
            <p v-if="txNonce!==null">Transaction nonce: <strong>{{txNonce}}</strong></p><p role="status">{{txMessage}}</p><p v-if="txHash" style="overflow-wrap:anywhere">{{txHash}}</p>
          </div>
        </div>
      </section>
      <section class="panel">
        <p class="eyebrow">TRANSACTION GUARDIAN · EDUCATIONAL FIXTURES</p>
        <h2>Clear signing versus blind signing</h2>
        <p class="muted">Read-only examples. No deployment, signing, simulation or broadcast. Host interpretation is not hardware verification.</p>
        <label>Scenario <select v-model.number="guardianSelected"><option v-for="(item,i) in guardianCases" :key="i" :value="i">{{item.title}}</option></select></label>
        <div v-if="guardianCases[guardianSelected]" style="overflow-wrap:anywhere">
          <h3>{{guardianCases[guardianSelected].report.kind}}</h3>
          <p>Contract: {{guardianCases[guardianSelected].report.target}}</p>
          <p>Chain ID: {{guardianCases[guardianSelected].report.chainId}}</p>
          <p>Registry identity: {{guardianCases[guardianSelected].report.token || 'Not established'}}</p>
          <p v-if="guardianCases[guardianSelected].report.recipient">Recipient / spender: {{guardianCases[guardianSelected].report.recipient}}</p>
          <p v-if="guardianCases[guardianSelected].report.amount !== undefined">Raw amount: {{String(guardianCases[guardianSelected].report.amount)}}</p>
          <ul><li v-for="warning in guardianCases[guardianSelected].report.warnings" :key="warning">{{warning}}</li></ul>
          <p class="muted">Contract behaviour has not been verified.</p>
        </div>
      </section>
      <section class="panel">
        <p class="eyebrow">LIVE SEPOLIA EXECUTION · EDUCATIONAL FIXTURE</p>
        <h2>Honeypot simulation</h2>
        <p>Read-only calls to a demonstration contract. No actual trades, custody or liquidity.</p>
        <p style="overflow-wrap:anywhere">{{HONEYPOT_FIXTURE}}</p>
        <button @click="runHoneyProbe" :disabled="honeyBusy">{{honeyBusy?'Running probes…':'Run buy and sell probes'}}</button>
        <p v-if="honeyError" role="alert">{{honeyError}}</p>
        <div v-if="honeyResult">
          <p>Block: {{String(honeyResult.blockNumber)}}</p>
          <p>Buy: {{honeyResult.buy.status}}</p>
          <p>Sell: {{honeyResult.sell.status}} {{honeyResult.sell.reason || ''}}</p>
          <strong role="status">{{honeyResult.restricted?'Warning: demonstrated selling restriction':'Inconclusive: expected restriction not established'}}</strong>
          <p class="muted">This tests fixture execution, not arbitrary DEX honeypot detection.</p>
        </div>
      </section>
      <section v-if="audioState!=='idle'" class="panel audio">
        <p class="eyebrow">CLIENT-SIDE AUDIO TEST</p><h2>Birdsong</h2>
        <p>{{audioPrompt}}</p>
        <p v-if="audioState==='playing'" class="muted">Playing a short, original synthesized bird-call sequence…</p>
        <template v-if="audioState==='confirm'">
          <strong>Could you hear the sound from your computer?</strong>
          <div class="actions"><button @click="confirmAudio(true)">Yes, I heard it</button><button class="secondary" @click="confirmAudio(false)">No sound</button></div>
        </template>
        <p v-if="audioState==='complete'">Client audio result: <strong>{{audioResult}}</strong></p>
        <p v-if="audioState==='error'" class="muted">Reconnect after checking browser audio permission.</p>
      </section>
      <section class="panel"><div class="section-head"><div><p class="eyebrow">DEVICE OUTPUT</p><h2>Serial console</h2></div><button class="secondary" @click="save">Export log</button></div>
        <pre>{{log}}</pre>
        <form @submit.prevent="submit"><input v-model="command" :disabled="!connected||busy" placeholder="Enter console command"><button :disabled="!connected||busy">Send</button></form>
      </section>
      <section v-if="debugEnabled" class="panel"><h2>Vue transaction debug</h2><p>Development only. Public transaction fields; no wallet secrets.</p><button class="secondary" @click="clearDebug">Clear debug log</button><pre>{{debugLog}}</pre></section>
      <footer>Audio is played by this computer. It does not test a physical speaker connected to BaoBaB.</footer>
    </main>
  `
}).mount('#app');

function wireCrc32(hex) {
  if (!/^(?:[0-9a-fA-F]{2})+$/.test(hex)) throw new Error('Invalid transaction wire');
  let crc = 0xffffffff;
  for (let i=0;i<hex.length;i+=2) {
    crc ^= parseInt(hex.slice(i,i+2),16);
    for(let j=0;j<8;j++) crc=(crc>>>1)^((crc&1)?0xedb88320:0);
  }
  return ((~crc)>>>0).toString(16).padStart(8,'0');
}
