<script>
  export let title;
  export let items;

  let open = true;
  let selected = "";
</script>

<section>
  <h2>{title}</h2>
  <button
    on:click={(event) => {
      open = !open;
    }}>{#if open} Hide {:else} Show {/if}</button
  >
  {#if open}
    {#each items as item}
      <button
        class={selected === item ? "tag selected" : "tag"}
        on:click={(event) => {
          selected = item;
        }}>{item}</button
      >
    {/each}
    <p>Selected: {selected || "none"}</p>
  {/if}
</section>
