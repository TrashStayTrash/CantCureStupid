// Rule definitions enforced by check-rules.mjs. Each rule receives a file and returns a list of violation messages.

export const MAX_LINES_PER_FILE = 175;
export const MAX_LINES_PER_STORE = 175;
export const MAX_STATE_FIELDS_PER_STORE = 8;

/** Data tables allowed to exceed the line limit. Add an entry only with the user's approval. */
export const LINE_LIMIT_EXEMPTIONS = {
  "src-tauri/src/domain/opening.rs": "openings data table",
  "src/types/opening.ts": "openings data table",
};

export const ALLOWED_FOLDERS_FRONTEND = ["api", "assets", "components", "helpers", "stores", "types", "views"];
export const ALLOWED_FOLDERS_BACKEND = [
  "api", "parsers", "domain", "business", "models", "schema", "commands", "enums",
  "sync", "stats", "storage", "helpers", "updater",
];

// Allowed on purpose: `tx` (database transaction), `conn` (database connection), `err` (error), `e` in a catch block.
const ABBREVIATED_NAMES = ["e", "res", "idx", "cb", "msg", "val", "tmp", "arr", "obj", "i", "j"];
const ABBREVIATED_NAMES_IN_CATCH = ABBREVIATED_NAMES.filter((abbreviatedName) => abbreviatedName !== "e");
const ABBREVIATED_DECLARATION = new RegExp(
  `\\b(?:const|let|var|let mut)\\s+(${ABBREVIATED_NAMES.join("|")})\\b(?!\\w)`,
);
const ABBREVIATED_ARROW_PARAMETER = new RegExp(`\\((${ABBREVIATED_NAMES.join("|")})\\)\\s*=>`);
const ABBREVIATED_CATCH_PARAMETER = new RegExp(`catch\\s*\\((${ABBREVIATED_NAMES_IN_CATCH.join("|")})\\)`);
const HEX_COLOR = /#[0-9a-fA-F]{3,8}\b/;
const COMMENTED_OUT_CODE = /^\s*\/\/\s*(await|const|let|var|import|fn|pub|use|return|if|for)\b.*[;{(=]/;

export function isGenerated(sourceText) {
  return sourceText.split("\n").slice(0, 5).some((line) => line.includes("Manual edits are lost"));
}

export function checkLineLimit(file) {
  if (LINE_LIMIT_EXEMPTIONS[file.relativePath]) return [];
  const limit = file.relativePath.startsWith("src/stores/") ? MAX_LINES_PER_STORE : MAX_LINES_PER_FILE;
  return file.lines.length > limit ? [`${file.lines.length} lines (max ${limit})`] : [];
}

export function checkStoreStateFields(file) {
  if (!file.relativePath.startsWith("src/stores/")) return [];
  const stateFieldCount = file.lines.filter((line) => /=\s*ref[<(]/.test(line)).length;
  return stateFieldCount > MAX_STATE_FIELDS_PER_STORE
    ? [`${stateFieldCount} state fields (max ${MAX_STATE_FIELDS_PER_STORE}): propose a split by business domain`]
    : [];
}

export function checkHexColors(file) {
  if (!file.relativePath.endsWith(".vue")) return [];
  return violationsPerLine(file, (line) => HEX_COLOR.test(line), "hex color: use the Vuetify theme in src/main.ts");
}

export function checkInvokePlacement(file) {
  const isFrontend = file.relativePath.startsWith("src/");
  const mayInvoke = file.relativePath.startsWith("src/api/") || file.relativePath.includes(".api.ts");
  if (!isFrontend || mayInvoke) return [];
  return violationsPerLine(file, (line) => /\binvoke\s*\(|@tauri-apps\/api\/core/.test(line), "invoke outside src/api/");
}

export function checkCommentedOutCode(file) {
  return violationsPerLine(file, (line) => COMMENTED_OUT_CODE.test(line), "commented-out code");
}

export function checkAbbreviatedNames(file) {
  return violationsPerLine(
    file,
    (line) =>
      ABBREVIATED_DECLARATION.test(line) ||
      ABBREVIATED_ARROW_PARAMETER.test(line) ||
      ABBREVIATED_CATCH_PARAMETER.test(line),
    "abbreviated variable name",
  );
}

function violationsPerLine(file, isViolation, message) {
  return file.lines
    .map((line, lineIndex) => (isViolation(line) ? `line ${lineIndex + 1}: ${message}` : null))
    .filter(Boolean);
}

export const FILE_RULES = [
  checkLineLimit, checkStoreStateFields, checkHexColors, checkInvokePlacement, checkCommentedOutCode,
  checkAbbreviatedNames,
];
