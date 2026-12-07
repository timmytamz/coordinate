import fs from "node:fs";
import path from "node:path";

const MAXIMUM_LINES = 300;
const SCANNED_FOLDERS = ["web/src", "web/tests", "server/src", "server/tests", "scripts"];
const SCANNED_EXTENSIONS = new Set([".ts", ".tsx", ".rs", ".mjs", ".css"]);
const ALLOWED_COMMENT = /(why:|eslint-disable|@ts-expect-error|Arrange|Act|Assert)/;
const COMMENT = /^\s*(\/\/|\/\*)/;
const SINGLE_LETTER_NAME = /\b(let|const)\s+(mut\s+)?[a-wz]\b|\|[a-wz]\|/;

function filesIn(folder) {
  if (!fs.existsSync(folder)) return [];
  return fs.readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const entryPath = path.join(folder, entry.name);
    if (entry.isDirectory()) return entry.name === "node_modules" ? [] : filesIn(entryPath);
    return SCANNED_EXTENSIONS.has(path.extname(entry.name)) ? [entryPath] : [];
  });
}

function problemsIn(file) {
  const lines = fs.readFileSync(file, "utf8").split("\n");
  const problems = [];
  if (lines.length > MAXIMUM_LINES) problems.push(`${file}: ${lines.length} lines, keep files under ${MAXIMUM_LINES}`);
  lines.forEach((line, index) => {
    if (COMMENT.test(line) && !ALLOWED_COMMENT.test(line)) problems.push(`${file}:${index + 1}: comment (names should explain, or start it with why:)`);
    if (SINGLE_LETTER_NAME.test(line)) problems.push(`${file}:${index + 1}: single-letter name`);
  });
  return problems;
}

function importNameOf(file) {
  return file.slice(0, file.length - path.extname(file).length).toLowerCase();
}

function caseOnlyClashes(files) {
  const firstWithName = new Map();
  return files.flatMap((file) => {
    const earlier = firstWithName.get(importNameOf(file));
    if (earlier === undefined) {
      firstWithName.set(importNameOf(file), file);
      return [];
    }
    return [`${file}: clashes with ${earlier} on Mac and Windows disks (same name apart from capitals or extension); rename one`];
  });
}

const scannedFiles = SCANNED_FOLDERS.flatMap(filesIn);
const problems = [...caseOnlyClashes(scannedFiles), ...scannedFiles.flatMap(problemsIn)];
problems.forEach((problem) => console.log(problem));
console.log(problems.length === 0 ? "quality: ok" : `quality: ${problems.length} problems`);
process.exit(problems.length === 0 ? 0 : 1);
