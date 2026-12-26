import { Component, h, Fragment, Prop, State } from "@stencil/core";

@Component({
  tag: "tag-list",
})
export class TagList {
  @Prop() title: any;
  @Prop() items: any;
  @State() open = true;
  @State() selected = "";

  componentDidLoad() {}

  render() {
    return (
      <section>
        <h2>{this.title}</h2>
        <button onClick={() => (this.open = !this.open)}>
          {this.open ? Hide : Show}
        </button>
        {this.open
          ? {this.items?.map((item) => ( <button class={this.selected === item ? "tag selected" : "tag"} onClick={() => (this.selected = item)} > {item} </button> ))} <p> Selected:{this.selected || "none"} </p>
          : null}
      </section>
    );
  }
}
