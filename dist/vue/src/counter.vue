<template>
  <div class="div-counter">
    <button @click="async (event) => (state.count = state.count + 1)">+</button>
    <template v-if="state.count > 0">
      <span>{{ state.count }}</span>
    </template>

    <template :key="index" v-for="(item, index) in state.items">
      <p>{{ item }}</p>
    </template>
  </div>
</template>

<script>
export default defineComponent({
  name: "counter",

  data() {
    return { count: 0, items: ["a", "b"] };
  },
});
</script>

<style scoped>
.div-counter {
  color: red;
  padding: 8px;
}
</style>
