import SwiftUI

struct TagList: View {
  let title: Any
  let items: Any
  @State private var open: Bool = true
  @State private var selected: String = ""

  var body: some View {
    Section {
    Text("")
    Button(action: { self.open = !self.open }) {
    Show {
    Text("Hide")
    }
    }
    Show {
    ForEach(self.items, id: \.self) { item in
    Button(action: { self.selected = item }) {
    VStack(alignment: .leading, spacing: 8) {
    
    }
    }
    }
    Text("")
    }
    }
  }
}

#if DEBUG
struct TagList_Previews: PreviewProvider {
  static var previews: some View {
    TagList(
      title: /* provide preview value */,
      items: /* provide preview value */
    )
  }
}
#endif
