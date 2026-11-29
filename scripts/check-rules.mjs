// Enforces the limits written in CLAUDE.md ("Enforced limits"). Node built-ins only.
// Usage (from the repo root): node scripts/check-rules.mjs   -> exit code 1 when a rule is broken.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { ALLOWED_FOLDERS_BACKEND, ALLOWED_FOLDERS_FRONTEND, FILE_RULES, isGenerated } from "./rule-checks.mjs";

const repositoryRoot = join(fileURLToPath(import.meta.url), "..", "..");
const CHECKED_EXTENSIONS = [".ts", ".vue", ".rs"];
const SOURCE_ROOTS = [
  { folder: "src", allowedFolders: ALLOWED_FOLDERS_FRONTEND },
  { folder: "src-tauri/src", allowedFolders: ALLOWED_FOLDERS_BACKEND },
];

function toRelativePath(absolutePath) {
  return relative(repositoryRoot, absolutePath).replaceAll("\\", "/");
}

function listFiles(folderPath) {
  return readdirSync(folderPath).flatMap((entryName) => {
    const entryPath = join(folderPath, entryName);
    return statSync(entryPath).isDirectory() ? listFiles(entryPath) : [entryPath];
  });
}

function loadHandWrittenFiles(sourceFolder) {
  return listFiles(join(repositoryRoot, sourceFolder))
    .filter((filePath) => CHECKED_EXTENSIONS.some((extension) => filePath.endsWith(extension)))
    .map((filePath) => {
      const sourceText = readFileSync(filePath, "utf8");
      return { relativePath: toRelativePath(filePath), sourceText, lines: sourceText.split("\n") };
    })
    .filter((file) => !isGenerated(file.sourceText));
}

function checkFolderLayout({ folder, allowedFolders }) {
  const folderPath = join(repositoryRoot, folder);
  return readdirSync(folderPath)
    .filter((entryName) => statSync(join(folderPath, entryName)).isDirectory())
    .filter((entryName) => !allowedFolders.includes(entryName))
    .map((entryName) => ({
      relativePath: `${folder}/${entryName}/`,
      messages: ["folder is not in the layer map of CLAUDE.md: ask the user before creating it"],
    }));
}

function checkFiles(sourceFolder) {
  return loadHandWrittenFiles(sourceFolder)
    .map((file) => ({ relativePath: file.relativePath, messages: FILE_RULES.flatMap((rule) => rule(file)) }))
    .filter((report) => report.messages.length > 0);
}

const reports = SOURCE_ROOTS.flatMap((sourceRoot) => [...checkFolderLayout(sourceRoot), ...checkFiles(sourceRoot.folder)]);

for (const report of reports) {
  console.log(report.relativePath);
  report.messages.forEach((message) => console.log(`  - ${message}`));
}
const violationCount = reports.reduce((total, report) => total + report.messages.length, 0);
console.log(violationCount === 0 ? "check-rules: all rules respected" : `check-rules: ${violationCount} violation(s) in ${reports.length} file(s)`);
process.exit(violationCount === 0 ? 0 : 1);
