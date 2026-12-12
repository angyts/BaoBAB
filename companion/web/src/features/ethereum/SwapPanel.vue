<script>
import { formatUnits } from 'viem';
export default { props: ["network","swapAmount","swapBps","busy","swapBusy","address","swapError","swapQuote","swapAllowance","connected","appActive"], emits: ["update:swapAmount","update:swapBps","refresh-swap","stage-swap"], methods: { formatUnits } }
</script>
<template>
<section class="panel" v-if="network==='sepolia'">
        <p class="eyebrow">UNISWAP V3 · SEPOLIA</p><h2>Swap USDC to WETH</h2>
        <label>USDC amount <input :value="swapAmount" @input="$emit('update:swapAmount', $event.target.value)" inputmode="decimal" :disabled="busy||swapBusy"></label>
        <label>Slippage (basis points) <input :value="swapBps" @change="$emit('update:swapBps', ($event.target.value === '' ? '' : Number($event.target.value)))" type="number" min="0" max="500" :disabled="busy||swapBusy"></label>
        <button @click="$emit('refresh-swap')" :disabled="!address||busy||swapBusy">Refresh quote and allowance</button>
        <p v-if="swapError" role="alert">{{swapError}}</p>
        <div v-if="swapQuote">
          <p>Expected: {{formatUnits(swapQuote.quotes[0].amountOut,18)}} WETH</p>
          <p>Minimum: {{formatUnits(swapQuote.quotes[0].minimumOut,18)}} WETH</p>
          <p>Pool fee: {{swapQuote.quotes[0].fee/10000}}% · Allowance: {{formatUnits(swapAllowance,6)}} USDC</p>
          <button @click="$emit('stage-swap', 'exact')" :disabled="busy||!connected||!appActive">Review exact approval</button>
          <button @click="$emit('stage-swap', 'unlimited')" :disabled="busy||!connected||!appActive">Review unlimited approval</button>
          <button class="secondary" @click="$emit('stage-swap', 'revoke')" :disabled="busy||!connected||!appActive||swapAllowance===0n">Revoke router allowance</button>
          <button @click="$emit('stage-swap', 'swap')" :disabled="busy||!connected||!appActive||swapAllowance<swapQuote.amountIn">Review swap</button>
          <p>Continue in the transaction review below. Refresh quote after approval confirmation. Quotes expire after 60 seconds.</p>
        </div>
      </section>
</template>
