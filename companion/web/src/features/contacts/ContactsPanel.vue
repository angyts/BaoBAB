<script>
export default {
  props: ['contacts','chainId','contactName','contactAddress'],
  emits: ['update:contactName','update:contactAddress','add-contact','use-recipient','remove-contact']
}
</script>
<template>
<section class="panel">
        <p class="eyebrow">LOCAL ADDRESS BOOK</p><h2>Contacts</h2>
        <p class="muted">Contacts are stored in this browser, separately for each network. Verify addresses independently before saving.</p>
        <form @submit.prevent="$emit('add-contact')"><input :value="contactName" @input="$emit('update:contactName', $event.target.value)" placeholder="Name" maxlength="48" required><input :value="contactAddress" @input="$emit('update:contactAddress', $event.target.value)" placeholder="0x recipient address" required><button>Save contact</button></form>
        <div v-for="item in contacts.filter(c=>c.chainId===chainId)" :key="item.address" style="margin-top:12px">
          <strong>{{item.name}}</strong><p style="overflow-wrap:anywhere">{{item.address}}</p>
          <div class="actions"><button class="secondary" @click="$emit('use-recipient', item.address)">Use recipient</button><button class="secondary" @click="$emit('remove-contact', item)">Remove</button></div>
        </div>
</section>
</template>
