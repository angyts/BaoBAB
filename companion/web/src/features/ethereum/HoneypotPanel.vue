<script>

export default { props: ["HONEYPOT_FIXTURE","honeyBusy","honeyError","honeyResult"], emits: ["run-honey-probe"] }
</script>
<template>
<section class="panel">
        <p class="eyebrow">LIVE SEPOLIA EXECUTION · EDUCATIONAL FIXTURE</p>
        <h2>Honeypot simulation</h2>
        <p>Read-only calls to a demonstration contract. No actual trades, custody or liquidity.</p>
        <p style="overflow-wrap:anywhere">{{HONEYPOT_FIXTURE}}</p>
        <button @click="$emit('run-honey-probe')" :disabled="honeyBusy">{{honeyBusy?'Running probes…':'Run buy and sell probes'}}</button>
        <p v-if="honeyError" role="alert">{{honeyError}}</p>
        <div v-if="honeyResult">
          <p>Block: {{String(honeyResult.blockNumber)}}</p>
          <p>Buy: {{honeyResult.buy.status}}</p>
          <p>Sell: {{honeyResult.sell.status}} {{honeyResult.sell.reason || ''}}</p>
          <strong role="status">{{honeyResult.restricted?'Warning: demonstrated selling restriction':'Inconclusive: expected restriction not established'}}</strong>
          <p class="muted">This tests fixture execution, not arbitrary DEX honeypot detection.</p>
        </div>
      </section>
</template>
