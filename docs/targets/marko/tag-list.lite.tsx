class {
  onCreate(input) {
    this.state = { open: true, selected: "" };
  }
}

<section>
  <h2>${input.title}</h2>
  <button on-click((event) => state.open = !state.open)>
    <if(state.open)> Hide</if> <else>Show</else>
  </button>
  <if(state.open)>
    <for|item| of=(input.items)>
      <button class=(state.selected === item ? 'tag selected' : 'tag') on-click((event) => state.selected = item)>
        ${item}
      </button>
    </for>
    <p>Selected: ${state.selected || 'none'}</p></if>
</section>
