import {createApp, ref} from 'vue/dist/vue.esm-bundler.js';
createApp({
 setup(){
 const connected=ref(false), log=ref(''), command=ref(''), busy=ref(false), output=ref('browser'), audioUrl=ref('');
 let port, reader, writer, reading, waiter;
 function append(s){log.value=(log.value+s).slice(-100000);}
 async function connect(){
 if(!navigator.serial) throw Error('Use desktop Chrome or Edge on localhost');
 port=await navigator.serial.requestPort(); await port.open({baudRate:1000000});
 writer=port.writable.getWriter(); reader=port.readable.getReader(); connected.value=true;
 reading=(async()=>{const decoder=new TextDecoder();let tail='';
 try{while(true){const {value,done}=await reader.read();if(done)break;const s=decoder.decode(value,{stream:true});append(s);tail+=s;let i;while((i=tail.indexOf('\n'))>=0){const line=tail.slice(0,i).trim();tail=tail.slice(i+1);if(waiter && line.includes(waiter.token)){waiter.resolve();}}tail=tail.slice(-2048);}}catch(e){append(String(e));}finally{connected.value=false;waiter?.reject(Error('Disconnected'));}})();
 }
 async function disconnect(){connected.value=false;waiter?.reject(Error('Disconnected'));await reader?.cancel();await reading;reader?.releaseLock();writer?.releaseLock();await port?.close();port=reader=writer=null;}
 async function send(s){if(!connected.value)throw Error('Not connected');await writer.write(new TextEncoder().encode(s+'\r'));}
 async function request(s,token){let timeout;try{const ack=new Promise((resolve,reject)=>{waiter={token,resolve,reject};timeout=setTimeout(()=>reject(Error('ACK timeout')),3000);});await Promise.all([send(s),ack]);}finally{clearTimeout(timeout);waiter=null;}}
 async function upload(event){
 const file=event.target.files[0];if(!file||busy.value)return;
 if(output.value==='browser'){if(audioUrl.value)URL.revokeObjectURL(audioUrl.value);audioUrl.value=URL.createObjectURL(file);append('\nBrowser audio selected; device speaker not tested.\n');return;}
 if(!connected.value){append('\nConnect device first.\n');return;}
 busy.value=true;let ctx;
 try{if(file.size>2_000_000)throw Error('File too large');ctx=new AudioContext();const decoded=await ctx.decodeAudioData(await file.arrayBuffer());const count=Math.min(4000,Math.floor(decoded.duration*16000));if(!count)throw Error('Empty audio');
 const offline=new OfflineAudioContext(1,count,16000);const source=offline.createBufferSource();source.buffer=decoded;source.connect(offline.destination);source.start();const pcm=(await offline.startRendering()).getChannelData(0);
 await request('app pcm begin '+count,'BBPCM BEGIN OK');
 for(let i=0;i<count;i+=16){const samples=Array.from(pcm.subarray(i,i+16),v=>(Math.round(Math.max(-1,Math.min(1,v))*512)&65535).toString(16).padStart(4,'0')).join('');await request('app pcm data '+i+' '+samples,'BBPCM DATA OK '+i);}
 await request('app pcm end','BBPCM END OK');append('\nTransfer verified; playback not enabled.\n');
 }catch(e){append('\n'+e+'\n');if(connected.value)await send('app pcm abort').catch(()=>{});}finally{await ctx?.close();busy.value=false;event.target.value='';}}
 function save(){const url=URL.createObjectURL(new Blob([log.value],{type:'text/plain'}));const a=document.createElement('a');a.href=url;a.download='baobab.log';a.click();URL.revokeObjectURL(url);}
 async function safe(fn){try{await fn();}catch(e){append('\n'+e+'\n');}}
 return {connected,log,command,busy,output,audioUrl,connect:()=>safe(connect),disconnect:()=>safe(disconnect),submit:()=>safe(async()=>{if(!busy.value)await send(command.value);}),upload,save};
 },
 template:`<main style="max-width:800px;margin:2rem auto;font:16px system-ui"><h1>BaoBAB lab</h1><button @click="connect" :disabled="connected">Connect</button> <button @click="disconnect" :disabled="!connected">Disconnect</button><p>{{connected?'Connected':'Disconnected'}}</p><h2>Debug</h2><pre style="height:300px;overflow:auto;background:#eee;padding:12px;white-space:pre-wrap">{{log}}</pre><form @submit.prevent="submit"><input v-model="command" :disabled="busy"><button :disabled="!connected||busy">Send</button></form><button @click="save">Export logs</button><h2>Audio</h2><label>Output <select v-model="output" :disabled="busy"><option value="browser">Browser (fallback)</option><option value="device">BaoBAB (experimental transfer only)</option></select></label><p v-if="output===\'device\'">First 250 ms, mono 16 kHz, conservative amplitude. Transfer only.</p><input type="file" accept="audio/*" @change="upload" :disabled="busy||(output===\'device\'&&!connected)"><audio v-if="output===\'browser\'&&audioUrl" :src="audioUrl" controls></audio></main>`
}).mount('#app');
