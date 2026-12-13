// Usage : npm run bump -- 0.2.0
// Met la version à jour partout (package.json, package-lock.json, Cargo.toml, tauri.conf.json, Cargo.lock).
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const version = process.argv[2];
if (!version || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) {
  console.error("Usage : npm run bump -- <x.y.z>   (ex. npm run bump -- 0.2.0)");
  process.exit(1);
}

const read = (path) => readFileSync(path, "utf8");

/** Remplace la première occurrence de `pattern` ; échoue si elle est introuvable (fichier modifié à la main ?). */
function replaceOnce(path, pattern, replacement) {
  const text = read(path);
  if (!pattern.test(text)) {
    console.error(`Impossible de trouver la version dans ${path}`);
    process.exit(1);
  }
  writeFileSync(path, text.replace(pattern, replacement));
}

// Remplacements ciblés (et non JSON.stringify) pour ne pas reformater les fichiers.
replaceOnce("package.json", /("version"\s*:\s*)"[^"]*"/, `$1"${version}"`);
replaceOnce("src-tauri/tauri.conf.json", /("version"\s*:\s*)"[^"]*"/, `$1"${version}"`);
// Première `version =` du fichier = celle de la section [package].
replaceOnce("src-tauri/Cargo.toml", /^(version\s*=\s*)"[^"]*"/m, `$1"${version}"`);

// package-lock.json : version racine + entrée du paquet racine ("packages": { "": { ... } }).
const lock = JSON.parse(read("package-lock.json"));
lock.version = version;
if (lock.packages?.[""]) lock.packages[""].version = version;
writeFileSync("package-lock.json", JSON.stringify(lock, null, 2) + "\n");

// Cargo.lock doit suivre, sinon `cargo ... --locked` échoue en CI.
execFileSync("cargo", ["check", "--manifest-path", "src-tauri/Cargo.toml", "--quiet"], { stdio: "inherit" });

console.log(`\nVersion ${version} appliquée. Ensuite :`);
console.log(`  git add -A && git commit -m "Release ${version}" && git push`);
