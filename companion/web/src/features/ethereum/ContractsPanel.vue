<script>

export default { props: ["registryEntries","address","contractBusy","contractAddress","contractError","contractResult"], emits: ["update:contractAddress","inspect-token","delete-contract","save-discovered"] }
</script>
<template>
<section class="panel">
        <p class="eyebrow">CONTRACT ADDRESS BOOK</p><h2>Contracts and token balances</h2>
        <p class="muted">Identity sources are not safety guarantees. Token signing requires the updated firmware. Use testnet funds only.</p>
        <div v-for="item in registryEntries" :key="item.address">
          <strong>{{item.name}} · {{item.symbol}}</strong> <span>{{item.source}}</span>
          <p style="overflow-wrap:anywhere">{{item.address}}</p>
          <button @click="$emit('inspect-token', item.address)" :disabled="!address||contractBusy">Read token balance</button>
          <button v-if="item.source==='user'" class="secondary" @click="$emit('delete-contract', item)">Remove</button>
        </div>
        <form @submit.prevent="$emit('inspect-token')"><input :value="contractAddress" @input="$emit('update:contractAddress', $event.target.value)" placeholder="Custom token contract 0x..." required><button :disabled="!address||contractBusy">Discover token</button></form>
        <p v-if="contractError" role="alert">{{contractError}}</p>
        <div v-if="contractResult">
          <strong>{{contractResult.known?.name || contractResult.metadata.name}}</strong>
          <p>{{contractResult.displayBalance}} {{contractResult.known?.symbol || contractResult.metadata.symbol}}</p>
          <p>Identity: {{contractResult.known?.source || 'Unverified on-chain metadata'}}</p>
          <p v-if="contractResult.metadataMismatch" role="alert">Warning: reported decimals differ from saved registry.</p>
          <p style="overflow-wrap:anywhere">{{contractResult.metadata.address}}</p>
          <button v-if="!contractResult.known" @click="$emit('save-discovered')">Save custom contract</button>
        </div>
      </section>
</template>
