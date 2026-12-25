package mitosisrs

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"testing"
)

var passedCases int

func counterSource(t *testing.T) string {
	t.Helper()
	path := filepath.Join("..", "..", "testdata", "components", "counter.lite.tsx")
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("read fixture %s: %v", path, err)
	}
	return string(data)
}

func newCtx(t *testing.T) *Ctx {
	t.Helper()
	ctx, err := New()
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	t.Cleanup(func() {
		if err := ctx.Close(); err != nil {
			t.Errorf("Close: %v", err)
		}
	})
	return ctx
}

func TestAdapter(t *testing.T) {
	cases := []struct {
		name string
		fn   func(t *testing.T)
	}{
		{"t1 targets", caseT1Targets},
		{"t2 compile react", caseT2CompileReact},
		{"t3 compile svelte", caseT3CompileSvelte},
		{"t4 compile unknown target", caseT4CompileUnknownTarget},
		{"t5 compile invalid source", caseT5CompileInvalidSource},
		{"t6 emit ir", caseT6EmitIR},
		{"t7 compile project", caseT7CompileProject},
		{"t8 compile project unknown target", caseT8CompileProjectUnknownTarget},
		{"t9 all-targets parity", caseT9AllTargetsParity},
	}
	for _, tc := range cases {
		tc := tc
		if t.Run(tc.name, tc.fn) {
			passedCases++
		}
	}
}

func caseT1Targets(t *testing.T) {
	ctx := newCtx(t)
	targets, err := ctx.Targets()
	if err != nil {
		t.Fatalf("Targets: %v", err)
	}
	if len(targets) != 21 {
		t.Fatalf("expected 21 targets, got %d: %v", len(targets), targets)
	}
	set := make(map[string]bool, len(targets))
	for _, target := range targets {
		set[target] = true
	}
	for _, want := range []string{"react", "svelte", "webcomponent"} {
		if !set[want] {
			t.Errorf("missing target %q in %v", want, targets)
		}
	}
}

func caseT2CompileReact(t *testing.T) {
	ctx := newCtx(t)
	code, err := ctx.Compile(counterSource(t), "react", "counter.lite.tsx")
	if err != nil {
		t.Fatalf("Compile react: %v", err)
	}
	if !strings.Contains(code, "function Counter") {
		t.Errorf("react output lacks `function Counter`")
	}
	if !strings.Contains(code, "useState") {
		t.Errorf("react output lacks `useState`")
	}
}

func caseT3CompileSvelte(t *testing.T) {
	ctx := newCtx(t)
	code, err := ctx.Compile(counterSource(t), "svelte", "counter.lite.tsx")
	if err != nil {
		t.Fatalf("Compile svelte: %v", err)
	}
	if !strings.Contains(code, "<script>") {
		t.Errorf("svelte output lacks `<script>`")
	}
	if !strings.Contains(code, "{#if count > 0}") {
		t.Errorf("svelte output lacks `{#if count > 0}`")
	}
}

func caseT4CompileUnknownTarget(t *testing.T) {
	ctx := newCtx(t)
	_, err := ctx.Compile(counterSource(t), "gibtsnicht", "counter.lite.tsx")
	if err == nil {
		t.Fatal("expected an error compiling unknown target, got nil")
	}
	if strings.TrimSpace(err.Error()) == "" {
		t.Fatal("error message is empty")
	}
	if !strings.Contains(err.Error(), "gibtsnicht") {
		t.Fatalf("error does not name offending target: %v", err)
	}
}

func caseT5CompileInvalidSource(t *testing.T) {
	ctx := newCtx(t)
	_, err := ctx.Compile("export default function (", "react", "counter.lite.tsx")
	if err == nil {
		t.Fatal("expected an error compiling invalid source, got nil")
	}
	if strings.TrimSpace(err.Error()) == "" {
		t.Fatal("error message is empty")
	}
}

func caseT6EmitIR(t *testing.T) {
	ctx := newCtx(t)
	ir, err := ctx.EmitIR(counterSource(t))
	if err != nil {
		t.Fatalf("EmitIR: %v", err)
	}
	var data map[string]any
	if err := json.Unmarshal([]byte(ir), &data); err != nil {
		t.Fatalf("EmitIR output is not valid JSON: %v", err)
	}
	if got, _ := data["@type"].(string); got != "@builder.io/mitosis/component" {
		t.Errorf("`@type` = %q, want %q", got, "@builder.io/mitosis/component")
	}
	if got, _ := data["name"].(string); got != "Counter" {
		t.Errorf("`name` = %q, want %q", got, "Counter")
	}
}

func caseT7CompileProject(t *testing.T) {
	ctx := newCtx(t)
	src := counterSource(t)
	files := map[string]string{
		"App.lite.tsx":    src,
		"Header.lite.tsx": strings.ReplaceAll(src, "Counter", "Header"),
	}
	out, err := ctx.CompileProject(files, "App.lite.tsx", "react")
	if err != nil {
		t.Fatalf("CompileProject: %v", err)
	}
	keys := make([]string, 0, len(out))
	for k := range out {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	if len(keys) != 2 || keys[0] != "App.jsx" || keys[1] != "Header.jsx" {
		t.Fatalf("output keys = %v, want [App.jsx Header.jsx]", keys)
	}
	if !strings.Contains(out["App.jsx"], "function Counter") {
		t.Errorf("App.jsx lacks `function Counter`")
	}
	if !strings.Contains(out["Header.jsx"], "function Header") {
		t.Errorf("Header.jsx lacks `function Header`")
	}
}

func caseT8CompileProjectUnknownTarget(t *testing.T) {
	ctx := newCtx(t)
	files := map[string]string{"App.lite.tsx": counterSource(t)}
	_, err := ctx.CompileProject(files, "App.lite.tsx", "gibtsnicht")
	if err == nil {
		t.Fatal("expected an error compiling project with unknown target, got nil")
	}
	if strings.TrimSpace(err.Error()) == "" {
		t.Fatal("error message is empty")
	}
	if !strings.Contains(err.Error(), "gibtsnicht") {
		t.Fatalf("error does not name offending target: %v", err)
	}
}

func firstDiffHint(expected, actual string) string {
	expLines := strings.Split(expected, "\n")
	actLines := strings.Split(actual, "\n")
	count := len(expLines)
	if len(actLines) > count {
		count = len(actLines)
	}
	for i := 0; i < count; i++ {
		e := "<missing>"
		if i < len(expLines) {
			e = expLines[i]
		}
		a := "<missing>"
		if i < len(actLines) {
			a = actLines[i]
		}
		if e != a {
			if len(e) > 120 {
				e = e[:120] + "..."
			}
			if len(a) > 120 {
				a = a[:120] + "..."
			}
			return fmt.Sprintf("first differing line %d: expected %q, got %q", i+1, e, a)
		}
	}
	return fmt.Sprintf("bytes differ (expected %d, got %d)", len(expected), len(actual))
}

func caseT9AllTargetsParity(t *testing.T) {
	ctx := newCtx(t)
	src := counterSource(t)
	targets, err := ctx.Targets()
	if err != nil {
		t.Fatalf("Targets: %v", err)
	}
	if len(targets) != 21 {
		t.Fatalf("expected 21 targets, got %d", len(targets))
	}
	for _, target := range targets {
		goldenPath := filepath.Join("..", "..", "testdata", "golden", "targets", "counter", target+".txt")
		expected, err := os.ReadFile(goldenPath)
		if err != nil {
			t.Fatalf("target %s: missing golden %s: %v", target, goldenPath, err)
		}
		actual, err := ctx.Compile(src, target, "counter.lite.tsx")
		if err != nil {
			t.Fatalf("target %s: compile failed: %v", target, err)
		}
		if actual != string(expected) {
			t.Fatalf("target %s: %s", target, firstDiffHint(string(expected), actual))
		}
	}
}

func TestMain(m *testing.M) {
	code := m.Run()
	os.Stdout.WriteString("adapter go: " + itoa(passedCases) + "/9\n")
	if passedCases != 9 {
		if code == 0 {
			code = 1
		}
	}
	os.Exit(code)
}

func itoa(n int) string {
	if n == 0 {
		return "0"
	}
	var digits []byte
	for n > 0 {
		digits = append([]byte{byte('0' + n%10)}, digits...)
		n /= 10
	}
	return string(digits)
}
