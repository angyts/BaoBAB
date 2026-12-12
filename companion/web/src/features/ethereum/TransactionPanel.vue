<script>
export default {
  props: ["recipient","asset","operation","amount","nonceOverride","busy","registryEntries","contactError","draft","speechStatus","reviewStep","txState","txMessage","connected","address","txNonce","txHash"],
  emits: ["change-field","prepareReview","replayReview","readRecipientOut","confirmReview","clearReview","requestSigning","broadcast"]
}
</script>
<template>
<section class="panel">
        <h2>Prepare transfer (experimental)</h2>
        <label>{{operation==='transfer'?'Recipient':'Spender'}} <input :value="recipient" @input="$emit('change-field', 'recipient', $event.target.value)" placeholder="0x address"></label>
        <label>Asset <select :value="asset" @change="$emit('change-field', 'asset', $event.target.value)" :disabled="busy"><option value="">ETH</option><option v-for="item in registryEntries.filter(c=>c.kind==='erc20')" :key="item.address" :value="item.address">{{item.symbol}} · {{item.source}} · {{item.address}}</option></select></label>
        <label>Operation <select :value="operation" @change="$emit('change-field', 'operation', $event.target.value)" :disabled="busy"><option value="transfer">Transfer</option><option v-if="asset" value="exact">Approve exact amount</option><option v-if="asset" value="unlimited">Approve unlimited</option><option v-if="asset" value="revoke">Revoke allowance</option></select></label><p v-if="operation==='unlimited'" role="alert">Unlimited approval can expose current and future token balances. Two separate hardware holds required.</p>
        <label v-if="operation!=='unlimited' && operation!=='revoke'">Amount <input :value="amount" @input="$emit('change-field', 'amount', $event.target.value)" inputmode="decimal" placeholder="1"></label>
        <label>Nonce (optional override)<input :value="nonceOverride" @input="$emit('change-field', 'nonceOverride', $event.target.value)" inputmode="numeric" placeholder="Automatic (pending nonce)"></label><p class="muted small">Manual nonce may replace a pending transaction or delay execution. Leave blank for automatic selection.</p><button @click="$emit('prepareReview')">Review transfer</button>
        <p v-if="contactError" role="alert">{{contactError}}</p>
        <div v-if="draft" style="margin-top:16px">
          <strong>{{draft.name ? 'Saved contact: '+draft.name : 'WARNING: Unknown recipient'}}</strong>
          <p>{{draft.speech}}</p><p v-if="draft.token" style="overflow-wrap:anywhere">Token contract: {{draft.token.address}} · {{draft.token.source}}</p><p style="overflow-wrap:anywhere">{{draft.address}}</p>
          <p class="muted">{{speechStatus}}</p>
          <button class="secondary" @click="$emit('replayReview')">Replay audio</button>
          <button class="secondary" @click="$emit('readRecipientOut')">Read address out</button>
          <p v-if="reviewStep===2">Double-check the entire recipient address. Confirm again only if correct.</p>
          <div class="actions"><button v-if="reviewStep>0 && reviewStep<3" @click="$emit('confirmReview')">{{reviewStep===2?'Confirm unknown recipient again':'Confirm review'}}</button><button class="secondary" @click="$emit('clearReview')">Cancel</button></div>
          <div v-if="txState==='expired'"><p role="alert">{{txMessage}}</p><button @click="$emit('prepareReview')">Refresh transaction</button></div>
          <div v-if="reviewStep===3">
            <button v-if="txState==='idle'" @click="$emit('requestSigning')" :disabled="!connected||!address">Request hardware signature</button>
            <button v-if="['retry','uncertain'].includes(txState)" @click="$emit('broadcast')">Retry broadcast / check status</button>
            <p v-if="txNonce!==null">Transaction nonce: <strong>{{txNonce}}</strong></p><p role="status">{{txMessage}}</p><p v-if="txHash" style="overflow-wrap:anywhere">{{txHash}}</p>
          </div>
        </div>
      </section>
</template>
