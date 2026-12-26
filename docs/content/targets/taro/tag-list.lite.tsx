/** @jsxImportSource react */
import * as React from "react";
import { useState } from "react";
import { View, Text, Button } from "@tarojs/components";

function TagList(props) {
  const [open, setOpen] = useState(() => true);
  const [selected, setSelected] = useState(() => "");

  return (
    <View>
      <View>{props.title}</View>
      <Button onClick={(event) => setOpen(!open)}>
        {open ? <>Hide</> : <>Show</>}
      </Button>
      {open ? (
        <>
          {props.items?.map((item) => (
            <Button onClick={(event) => setSelected(item)}>{item}</Button>
          ))}
          <View>
            Selected: {selected || "none"}
          </View>
        </>
      ) : null}
    </View>
  );
}

export default TagList;
