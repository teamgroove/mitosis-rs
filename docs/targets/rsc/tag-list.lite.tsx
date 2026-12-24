"use client";
/** @jsxImportSource react */
import * as React from "react";
import { useState } from "react";

function TagList(props) {
  const [open, setOpen] = useState(() => true);
  const [selected, setSelected] = useState(() => "");

  return (
    <section>
      <h2>{props.title}</h2>
      <button onClick={(event) => setOpen(!open)}>
        {open ? <>Hide</> : <>Show</>}
      </button>
      {open ? (
        <>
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
        </>
      ) : null}
    </section>
  );
}

export default TagList;
