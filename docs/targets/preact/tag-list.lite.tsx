/** @jsx h */
import { h, Fragment } from "preact";
import { useState } from "preact/hooks";

function TagList(props) {
  const [open, setOpen] = useState(() => true);
  const [selected, setSelected] = useState(() => "");

  return (
    <section>
      <h2>{props.title}</h2>
      <button onClick={(event) => setOpen(!open)}>
        {open ? <Fragment>Hide</Fragment> : <Fragment>Show</Fragment>}
      </button>
      {open ? (
        <Fragment>
          {props.items?.map((item) => (
            <button
              className={selected === item ? "tag selected" : "tag"}
              onClick={(event) => setSelected(item)}
            >
              {item}
            </button>
          ))}
          <p>
            Selected: {selected || "none"}
          </p>
        </Fragment>
      ) : null}
    </section>
  );
}

export default TagList;
