<section x-data="tagList()">
  <h2><span x-html="title"></span></h2>
  <button x-on:click="open = !open">
    <template x-if="open">Hide</template>
  </button>
  <template x-if="open">
    <template x-for="item in items">
      <button
        x-bind:class="selected === item ? 'tag selected' : 'tag'"
        x-on:click="selected = item"
      >
        <span x-html="item"></span>
      </button>
    </template>
    <p>
      Selected:
      <span x-html="selected || 'none'"></span>
    </p>
  </template>
</section>
<script>
  document.addEventListener("alpine:init", () => {
    Alpine.data("tagList", () => ({
      open: true,
      selected: "",
    }));
  });
</script>
