import * as React from "react";
import { View, Text, Button } from "react-native";
import { useState } from "react";

function TagList(props) {
  const [open, setOpen] = useState(() => true);
  const [selected, setSelected] = useState(() => "");

  return (
    <View>
      <View>
        <Text>{props.title}</Text>
      </View>
      <Button onPress={(event) => setOpen(!open)}>
        {open ? (
          <>
          <Text>Hide</Text>
          </>
        ) : (
          <>
          <Text>Show</Text>
          </>
        )}
      </Button>
      {open ? (
        <>
        {props.items?.map((item) => (
        <Button onPress={(event) => setSelected(item)}>
        <Text>{item}</Text>
        </Button>
        ))}
        <View>
        <Text>Selected: </Text>
        <Text>{selected || "none"}</Text>
        </View>
        </>
      ) : null}
    </View>
  );
}

export default TagList;
