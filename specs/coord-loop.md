# Loop-Auftrag Koordinator — mitosis-rs (abgeleitet aus templates/coord-loop.md)

Dies ist der stehende Auftrag. Er ersetzt jeden frei formulierten Prompt. Abweichungen nur, wenn
René sie für diesen Lauf anordnet.

Repo `/home/agents/workspace/projects/mitosis-rs`, Branch **`main`**, Run **r5**, Specs unter
`specs/`, Gate **`./scripts/check.sh`**, Reviews unter `reviews/`.

## Regeln der Parallelität

1. **Bis zu 3 Lanes in Flug** (Worktree + Worker + Task). Ist eine Lane gemergt, rückt die nächste
   Bean nach.
2. **Datei-Exklusivität, allgemein.** Jede Lane-Spec nennt ihre Dateimenge. Zwei gleichzeitige Lanes
   dürfen sich in keiner Datei überschneiden; Überschneidung heißt: nur eine startet, die andere
   bekommt den Vermerk „wartet auf <lane>".

   Zwei harte Grenzen, alles andere entscheidest du:
   - **Nie zwei `ir.rs`-schwere Features gleichzeitig** (createContext, `useRef`/`forwardRef`,
     `useStyle`) — sie schreiben dieselben IR-Strukturen um.
   - **Nie zwei Lanes in derselben Datei.** Überschneiden sich zwei Kandidaten nur in einer Datei,
     schneide die Dateimenge präziser (nenne die Funktionen), statt die Lane zu verschieben.

   Ziel: **drei Slots gefüllt halten.** Fällt eine Lane weg, rückt in derselben Runde die nächste
   Bean nach — nicht erst beim nächsten Poll. Sind weniger als drei Kandidaten mit disjunkter
   Dateimenge da, sag im Bericht, welcher Kandidat woran scheitert, statt still mit einem Slot zu
   laufen.
3. **`.beans/` gehört dir.** Kein Worker ändert Bean-Dateien, Status oder Titel.
4. **Merge seriell, Lane vorher heben.**
   ```bash
   git -C <lane> merge main            # Konflikte hier sichtbar machen
   ./scripts/check.sh                  # Gate in der Lane erneut
   git -C <repo> merge --no-ff feat/<lane>
   ./scripts/check.sh                  # Gate auf main
   ```
   Konflikt beim Heben: nicht raten, Befunde an den Autor, Lane bleibt stehen, Bean `in-progress`.
5. **Review ist ein Artefakt, kein Gedanke.** Frischer Agent mit eigenem Kontext
   (`reviewer-shell` als Hintergrund-Kind mit `async: true`, oder eine eigene opencode-Review-Lane),
   höchstens zwei gleichzeitig, nie der Autor, nie du. Der Reviewer fährt das Gate selbst und
   schreibt `reviews/<bean-id>-<lane>.md` im Format von `reviews/README.md`, endend mit
   `VERDICT: pass` oder `VERDICT: fail`. **Kein Merge ohne diese Datei mit `pass`.**
   Ein `pre-merge-commit`-Hook setzt das zusätzlich mechanisch durch: ein Merge auf `main` ohne
   Review-Datei für die Lane wird abgelehnt.
6. **Ein Poll für alle.** Alle 60 s `horch task list --json` + `horch check --peek --json`, dann
   handeln: Fragen beantworten, Escalations lesen, `completed` Tasks zum Review schicken, `failed`
   an den Autor. Obergrenze 20 Runden pro Wartephase, danach Status melden und weiter.
7. **Lane-Kind `opencode`** (funktioniert hier mit ctx und codegraph). Jede Lane-Spec entsteht aus
   `specs/TEMPLATE.md`; neu gestartete Lane-Worktrees bekommen einmal `codegraph init -y`.

## Ein Durchgang

1. **Board lesen:** `beans list --json`; frei ist `status == "todo"`.
2. **Wählen:** Kandidaten nach prüfbarer Abnahme (Zahl, Datei, Exit-Code) und disjunkter Dateimenge,
   bis 3 Lanes in Flug sind.
3. **Pro Lane:** Worktree auf `feat/<thema>-<beanid>` von `main`, Workspace, `herdr agent start`,
   `interactive_ready == true` prüfen, `horch worker register`, `horch task create --spec-file`,
   `horch dispatch`. Reihenfolge ist Pflicht — ohne die Prüfung landet der Prompt in einer nackten
   Shell und der Task gilt trotzdem als dispatched.
4. **Warten:** Regel 6.
5. **Fertige Lane reviewen:** Reviewer starten (Regel 5), auf die Datei warten, nicht auf ein Gefühl.
6. **Entscheiden:**
   - `pass` → Merge-Serie (Regel 4), Bean `completed`, `.beans/` committen, betroffene Zeilen und
     die Zählzeile in `docs/content/JSX-LITE.md` prüfen, `codegraph sync` in `main`, dann Abbau:
     `horch worker release`, `git worktree remove`, `git branch -d`, `herdr workspace close`.
   - `fail` → Befunde an den Autor, Bean bleibt `in-progress`, kein Merge.
   - Befunde, die eigene Arbeit sind, werden Beans — nicht Prosa im Bericht.
7. **Melden:** eine kurze Zeile pro Lane, mit Urteil, Gate-Zahlen und Review-Datei. Keine Backticks
   im `horch`-Body (die Pane-Shell wertet sie aus), Berichte sonst als Datei.

## Grenzen

- Kein Merge ohne `VERDICT: pass` in `reviews/<bean-id>-<lane>.md`.
- Ein Worktree mit uncommitteten Änderungen wird nicht entfernt — erst melden.
- `horch worker release` verweigert bei uncommitteten Änderungen: vorher committen, dann abbauen.
- Einen `ready`-Task ohne Pane nicht mitdispatchen (Doppel zu einem laufenden Task derselben Bean).
- Gate nicht grün machen: rote Pins oder Fixtures sind ein Befund, niemals ein Artefakt zum
  Nachziehen.
- Fehlt ein Werkzeug: melden, nicht bauen.
