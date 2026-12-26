import { LitElement, html } from "lit";
import { customElement, property, state } from "lit/decorators.js";

// IR gap: the For key is not represented in the IR; lists are rendered without a key attribute.
@customElement("tag-list")
export default class TagList extends LitElement {
  @property() title!: any;
  @property() items!: any;

  @state() open = true;
  @state() selected = "";

  render() {
    return html`
      <section>
        <h2>${this.title}</h2>
        <button @click=${() => { this.open = !this.open; }}>${this.open ? html`Hide` : html`Show`}</button>
        ${this.open
          ? html`${this.items?.map(
            (item) => html`<button class=${this.selected === item ? "tag selected" : "tag"} @click=${() => { this.selected = item; }}>${item}</button>`
          )}
          <p>Selected: ${this.selected || "none"}</p>`
          : null}
      </section>
    `;
  }
}
