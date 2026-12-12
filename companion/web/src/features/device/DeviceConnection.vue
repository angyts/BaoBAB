<script>
export default {
  props: ['connected', 'appActive', 'browserSupported', 'connectionError', 'protocolVersion'],
  emits: ['connect', 'disconnect']
}
</script>
<template>
      <section class="panel connection">
        <div><strong>USB serial</strong><p class="muted">{{browserSupported?'Desktop Chrome or Edge · 1,000,000 baud':'Web Serial is not supported in this browser'}}</p></div>
        <div class="actions"><button @click="$emit('connect')" :disabled="connected||!browserSupported">Connect device</button><button class="secondary" @click="$emit('disconnect')" :disabled="!connected">Disconnect</button></div>
        <p role="status">{{!connected ? "Please connect your BaoBAB device." : !appActive ? "Please open the Ethereum app on your BaoBAB." : "Ethereum app active."}}</p>
        <p v-if="connectionError" role="alert">{{connectionError}}</p><p class="muted small">Protocol: {{protocolVersion}}</p>
      </section>
</template>
