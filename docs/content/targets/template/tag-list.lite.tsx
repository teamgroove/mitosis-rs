export default function template(props) {
  let state = { open: true, selected: "" };

  return `<section ><h2 >${props.title}</h2> <button >${
    !state.open ? "" : `Hide`
  }</button> ${
    !state.open
      ? ""
      : `${props.items
        ?.map(
          (item) =>
            `<button class="${state.selected === item ? "tag selected" : "tag"}" >${
              item
            }</button>`
        )
        .join("")} <p >Selected: ${state.selected || "none"}</p>`
  }</section>`;
}
