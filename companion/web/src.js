import { createApp, ref, onBeforeUnmount } from 'vue/dist/vue.esm-bundler.js';
import { parseCompanionLine, formatAudioResult } from './protocol.js';
import './style.css';
import { networks, parseAddress, getBalance } from './ethereum.js';

createApp({
  setup() {
    const connected = ref(false);
    const network = ref('sepolia');
    const rpc = ref(networks.sepolia.rpc);
    const address = ref('');
    const balance = ref('');
    const walletError = ref('');
    const balanceBusy = ref(false);
    let requestEpoch = 0;
    function invalidateBalance() { requestEpoch++; balance.value = ''; walletError.value = ''; balanceBusy.value = false; }
    function changeNetwork() { rpc.value = networks[network.value].rpc; invalidateBalance(); }
    function resetRpc() { rpc.value = networks[network.value].rpc; invalidateBalance(); }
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
      await writer.write(new TextEncoder().encode(line + '\r'));
    }

    async function handleLine(line) {
      const found = parseAddress(line);
      if (found && found !== address.value) { address.value = found; invalidateBalance(); }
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
          connected.value = false;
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
      connected.value = false;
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
      reader?.cancel().catch(() => {});
      audioContext?.close().catch(() => {});
    });

    return {
      connected, log, command, busy, audioState, audioPrompt, audioResult,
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
        <p class="muted small">Protocol: {{protocolVersion}} · Audio is unlocked by the Connect gesture.</p>
      </section>
      <section class="panel">
        <p class="eyebrow">ETHEREUM · READ ONLY</p><h2>Wallet</h2>
        <label>Network <select v-model="network" @change="changeNetwork"><option v-for="(item,key) in networks" :key="key" :value="key">{{item.name}}</option></select></label>
        <p class="muted small">Chain ID: {{networks[network].chainId}} · Network selection applies to browser balance only.</p>
        <label>RPC URL <input v-model="rpc" @input="invalidateBalance" type="url" autocomplete="off" spellcheck="false"></label>
        <div class="actions"><button class="secondary" @click="resetRpc">Reset default RPC</button><button @click="readAddress" :disabled="!connected">Read device address</button></div>
        <p class="muted">Public wallet address</p><p style="overflow-wrap:anywhere">{{address || 'Read address from BaoBAB'}}</p>
        <h2>{{balance === '' ? '—' : balance}} ETH</h2>
        <button @click="refreshBalance" :disabled="!address||balanceBusy">{{balanceBusy?'Loading…':'Refresh balance'}}</button>
        <p v-if="walletError" role="alert">{{walletError}}</p>
        <p class="muted small">RPC provider receives your public address. Verify receiving address on device. No signing or seed export.</p>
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
      <footer>Audio is played by this computer. It does not test a physical speaker connected to BaoBaB.</footer>
    </main>
  `
}).mount('#app');
