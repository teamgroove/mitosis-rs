# Zwei Betriebsarten

Seit dem 22.12.2026 hat `mitosis-rs` zwei Modi. Die Entscheidung: **aufgeräumt ist der Standard,
byte-gleich ist der Kompatibilitätsmodus.** Das Messinstrument bleibt damit erhalten, ohne dass
seine Eigenheiten das Produkt bestimmen.

## Standard (ohne Schalter)

- **Ein** abschließendes Newline nach der Ausgabe, keine Leerzeile.
- Aufruffehler enden mit **Exit 2** (Unix-Konvention: 1 = Verarbeitungsfehler, 2 = Aufruf).
- Das ist die Fassung, die ein Nutzer bekommt.

## `--compat`

Bildet die Original-CLI byte-genau nach, einschließlich ihrer Eigenheiten:

- hängt ein **zusätzliches** Newline an (das Original tut das über seinen `print`-Pfad),
- beantwortet Aufruffehler mit **Exit 1**.

Dieser Modus ist die Grundlage von `scripts/gate.sh` (75 aufgezeichnete Fälle, byte-genau),
`scripts/compare.py` und `scripts/challenges.py`. Alle drei rufen das Binary mit `--compat` auf —
sie prüfen die Kompatibilität, nicht den Standard.

## Warum nicht einfach „nur noch besser"

Ein Port, der während der Portierung „verbessert", kann Fehler und Absicht nicht mehr
unterscheiden. Der byte-genaue Modus ist der einzige Zustand, in dem bewiesen ist, dass die
Übersetzung stimmt. Er bleibt deshalb als Regressionsnetz — nicht als Produkt.

Beleg für den Nutzen: der Vue-Generator verlor beim Merge der Props-Lane eine Leerzeile nach
`Show`-Blöcken. Die Quote im Herausforderungs-Korpus blieb unverändert (dort wird Whitespace
normalisiert), `check.sh` war grün — **nur das Byte-Gate hat es gefunden.**

## Was noch aufgeräumt werden muss (Reihenfolge nach Sichtbarkeit)

1. **Builder.io-Reste im HTML**: `data-el="…"`-Attribute und `<!-- state.count -->`-Kommentare
   sind Laufzeit-Artefakte der Builder-Plattform. In eigenständigem HTML sind sie sinnlos.
2. **CSS-Klassennamen im Vue-Output**: `class="div"` entsteht aus der CSS-Namespace-Logik des
   Originals und kollidiert mit echten Klassennamen.
3. **Versteckte Laufzeit-Abhängigkeiten**: React-Ausgabe zieht `valtio/utils` (`useLocalProxy`),
   Svelte-Ausgabe `on-change`. Beides wird nirgends deklariert; wer den Output einbaut, bekommt
   einen Laufzeitfehler.
4. **Babel-Altlast im Transpile**: `export const x` wird zu `const x;` + `export { x }` umgruppiert.

Punkte 1–3 sitzen im Generator und werden nach der Context-Lane angegangen (dieselben Dateien).
Punkt 4 sitzt im Transpile und ist unabhängig.
