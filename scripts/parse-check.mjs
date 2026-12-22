// Parst Svelte- und Vue-Ausgabe mit den Original-Compilern.
//
// Aufruf: node scripts/parse-check.mjs <svelte|vue> [dateiname] < quelle
// Die Pakete werden über NODE_PATH gefunden (z. B.
// NODE_PATH=/home/agents/workspace/projects/mitosis-astro-demo/node_modules).
// Exit 0 = gültig, 1 = Parser-Fehler, 2 = Paket/Umgebung fehlt.
import fs from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const target = process.argv[2];
const filename = process.argv[3] || (target === "vue" ? "input.vue" : "input.svelte");
const source = fs.readFileSync(0, "utf8");

function line(text) {
  return String(text).replace(/\s+/g, " ").trim();
}

function failPackage(name, err) {
  process.stderr.write(
    `Paket ${name} fehlt oder ist nicht ladbar (NODE_PATH=${process.env.NODE_PATH ?? ""}): ${line(err?.message ?? err)}\n`,
  );
  process.exit(2);
}

function report(errors) {
  const cleaned = errors.map((e) => line(e?.message ?? e)).filter(Boolean);
  for (const message of cleaned) process.stdout.write(message + "\n");
  process.exit(1);
}

if (target === "svelte") {
  let svelte;
  try {
    svelte = require("svelte/compiler");
  } catch (err) {
    failPackage("svelte/compiler", err);
  }
  try {
    svelte.compile(source, { filename });
  } catch (err) {
    report([err]);
  }
  process.exit(0);
}

if (target === "vue") {
  let vue;
  try {
    vue = require("@vue/compiler-sfc");
  } catch (err) {
    failPackage("@vue/compiler-sfc", err);
  }

  const errors = [];
  let descriptor;
  try {
    const parsed = vue.parse(source, { filename });
    descriptor = parsed.descriptor;
    errors.push(...parsed.errors);
  } catch (err) {
    errors.push(err);
  }

  if (descriptor && errors.length === 0) {
    if (descriptor.template) {
      try {
        const result = vue.compileTemplate({
          source: descriptor.template.content,
          filename,
          id: "validate",
        });
        errors.push(...result.errors);
      } catch (err) {
        errors.push(err);
      }
    }
    if (descriptor.script || descriptor.scriptSetup) {
      try {
        vue.compileScript(descriptor, { id: "validate" });
      } catch (err) {
        errors.push(err);
      }
    }
  }

  if (errors.length > 0) report(errors);
  process.exit(0);
}

process.stderr.write(`unbekanntes Ziel für parse-check: ${target}\n`);
process.exit(2);
