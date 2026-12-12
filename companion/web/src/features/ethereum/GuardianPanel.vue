<script>

export default { props: ["guardianSelected","guardianCases"], emits: ["update:guardianSelected"] }
</script>
<template>
<section class="panel">
        <p class="eyebrow">TRANSACTION GUARDIAN · EDUCATIONAL FIXTURES</p>
        <h2>Clear signing versus blind signing</h2>
        <p class="muted">Read-only examples. No deployment, signing, simulation or broadcast. Host interpretation is not hardware verification.</p>
        <label>Scenario <select :value="guardianSelected" @change="$emit('update:guardianSelected', ($event.target.value === '' ? '' : Number($event.target.value)))"><option v-for="(item,i) in guardianCases" :key="i" :value="i">{{item.title}}</option></select></label>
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
</template>
