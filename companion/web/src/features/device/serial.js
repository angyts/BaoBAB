// Web Serial transport; transaction policy is supplied by the caller.
export function createSerialTransport({ connected, connectionError, onConnected, onDisconnected, handleLine, canContinueSigning, append, debug }) {
    const browserSupported = 'serial' in navigator;
    let port, reader, writer, reading;
    let decoder = new TextDecoder();
    let lineBuffer = '';
    async function sendLine(line) {
      if (!writer || !connected.value) throw new Error('Serial device is not connected');
      const bytes=new TextEncoder().encode(line+'\r');
      if(!line.startsWith('eth sign ')){await writer.write(bytes);return;}
      const activeWriter=writer;
      debug('serial.paced','8 bytes per 40 ms');
      for(let offset=0;offset<bytes.length;offset+=8){
        if(writer!==activeWriter||!connected.value||!canContinueSigning())throw new Error('Signing upload interrupted');
        await activeWriter.write(bytes.slice(offset,offset+8));
        if(offset+8<bytes.length)await new Promise(resolve=>setTimeout(resolve,40));
      }
    }


    async function connect() {
      if (!browserSupported) throw new Error('Web Serial requires desktop Chrome or Edge on localhost/HTTPS');
      port = await navigator.serial.requestPort();
      await port.open({ baudRate: 1000000 });
      writer = port.writable.getWriter();
      reader = port.readable.getReader();
      connected.value = true;
      onConnected();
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
          connectionError.value = String(error);
        } finally {
          connected.value = false; onDisconnected();
                }
      })();
    }

    async function disconnect() {
      connected.value = false; onDisconnected();
      await reader?.cancel();
      await reading;
      reader?.releaseLock();
      writer?.releaseLock();
      await port?.close();
      port = reader = writer = null;
      append('\n[serial] disconnected\n');
    }


    function cancelRead() { reader?.cancel().catch(() => {}); }
    return { browserSupported, sendLine, connect, disconnect, cancelRead };
}
