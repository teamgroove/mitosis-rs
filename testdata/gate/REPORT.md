# App replay

Build: `scripts/mine.sh`

Passed: 88/90

Fallback rate: not reported by this build

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 2 | `4892d381` | `stdout` | text |

## Failing cases

### repro-svelte

Arguments: `repro svelte`

at stdout, line 1, column 18, char 17: expected "…div class=\"div\">⟨⟩", got "…div class=\"div\">⟨<⟩div class=\"div\">…"

stdout:

```diff
- <div class="div">
-   <div class="div-2">first</div>
-   <div class="div-3">second</div>
- </div>
+ <div class="div"><div class="div">first</div><div class="div">second</div></div>
  
  <style>
    .div {
  ⋮
      flex-direction: column;
      gap: 8px;
      padding: 10px;
-   }
-   .div-2 {
-     width: 100px;
-     height: 20px;
-     color: red;
-   }
-   .div-3 {
-     width: 200px;
-     height: 40px;
-     color: blue;
    }
  </style>
```

### repro-vue

Arguments: `repro vue`

at stdout, line 3, column 20, char 50: expected "… <div class=\"div⟨-⟩2\">first</div>", got "… <div class=\"div⟨\"⟩>first</div>"

stdout:

```diff
  <template>
    <div class="div">
-     <div class="div-2">first</div>
-     <div class="div-3">second</div>
+     <div class="div">first</div>
+     <div class="div">second</div>
    </div>
  </template>
  
  ⋮
    flex-direction: column;
    gap: 8px;
    padding: 10px;
- }
- .div-2 {
-   width: 100px;
-   height: 20px;
-   color: red;
- }
- .div-3 {
-   width: 200px;
-   height: 40px;
-   color: blue;
  }
  </style>
```
