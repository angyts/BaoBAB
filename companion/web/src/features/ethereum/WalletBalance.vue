<script>
export default {
  props: ['networks','network','rpc','connected','appActive','address','balance','balanceBusy','walletError'],
  emits: ['network-change','rpc-change','reset-rpc','read-address','refresh-balance']
}
</script>
<template>
      <section class="panel">
        <p class="eyebrow">ETHEREUM · READ ONLY</p><h2>Wallet</h2>
        <label>Network <select  :value="network" @change="$emit('network-change', $event.target.value)"><option v-for="(item,key) in networks" :key="key" :value="key">{{item.name}}</option></select></label>
        <p class="muted small">Chain ID: {{networks[network].chainId}} · Network selection applies to browser balance only.</p>
        <label>RPC URL <input :value="rpc" @input="$emit('rpc-change', $event.target.value)" type="url" autocomplete="off" spellcheck="false"></label>
        <div class="actions"><button class="secondary" @click="$emit('reset-rpc')">Reset default RPC</button><button @click="$emit('read-address')" :disabled="!connected||!appActive">Read device address</button></div>
        <p class="muted">Public wallet address</p><p style="overflow-wrap:anywhere">{{address || 'Read address from BaoBAB'}}</p>
        <h2>{{balance === '' ? '—' : balance}} ETH</h2>
        <button @click="$emit('refresh-balance')" :disabled="!address||balanceBusy">{{balanceBusy?'Loading…':'Refresh balance'}}</button>
        <p v-if="walletError" role="alert">{{walletError}}</p>
        <p class="muted small">RPC provider receives your public address. Verify receiving address on device. No signing or seed export.</p>
      </section>
</template>
