<template>
  <section>
    <h2>{{ title }}</h2>
    <button @click="async (event) => (open = !open)">
      <template v-if="open"> Hide </template>

      <template v-else> Show </template>
    </button>
    <template v-if="open">
      <template :key="index" v-for="(item, index) in items">
        <button :class="selected === item ? 'tag selected' : 'tag'" @click="async (event) => (selected = item)">
          {{ item }}
        </button>
      </template>
      <p>Selected: {{ selected || "none" }}</p>
    </template>
  </section>
</template>

<script>
import { defineComponent } from "vue";

export default defineComponent({
  name: "tag-list",

  props: ["title", "items"],

  data() {
    return { open: true, selected: "" };
  },
});
</script>
