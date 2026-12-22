# Gate

Das Gate läuft mit einem Befehl:

    scripts/gate.sh

Es baut `target/debug/mitosis-rs`, prüft die Aufzeichnung in `rust/app-cases` gegen `testdata/gate/inputs.jsonl` und die aktuelle Vorlage, zeichnet bei fehlenden oder veralteten Fällen mit `scripts/orig.sh` neu auf und spielt danach alle Fälle mit `scripts/mine.sh` ab. Ergebnisse: `testdata/gate/report.json` und `testdata/gate/REPORT.md`.

Ein grünes Gate (Exit 0) bedeutet: Jeder aufgezeichnete Fall – 25 Eingaben plus 50 generierte Semantic Traps – liefert mit dem Port exakt denselben Exit-Code, dasselbe stdout und dasselbe stderr wie das aktuelle Original. Verglichen wird byte-genau, ohne Normalisierung von Whitespace oder Fehlermeldungen.

Ein grünes Gate bedeutet nicht: Korrektheit außerhalb der aufgezeichneten Fälle, Übereinstimmung mit statischen Goldens oder Prettier-konforme Formatierung. Rote Läufe werden mit Exit 1 und den Abweichungen im Bericht beendet; Fälle werden dabei nicht reduziert.
