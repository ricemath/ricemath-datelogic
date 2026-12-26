// Writes the generated files of the Excel (Office.js) package from the signatures of wasm/js:
//   excel/src/spec.generated.ts   the table of functions that the package carries
//   excel/functions.json          the metadata of the custom functions
//   excel/manifest.xml            the add-in manifest
// and the column "Excel possible" of docs/language-surface.md.
// Usage: node tools/gen_excel.mjs [--check]   (--check changes nothing and fails when a file is old)
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const { signatures } = await import(pathToFileURL(join(ROOT, 'wasm', 'js', 'signatures.js')).href);
const check = process.argv.includes('--check');

const IN = { i64: 'number', i32: 'number', u32: 'number', size: 'number', f64: 'number', text: 'text', i64s: 'numbers', datetime: 'datetime' };
const OUT = { 'o:i64': 'number', 'o:i32': 'number', 'o:u32': 'number', 'o:text': 'text', 'o:datetime': 'datetime', 'o:u32x12': 'numbers', 'o:datetimes': 'dates' };
const HANDLE = 'needs a handle or a table that a sheet cell cannot hold';
const DIFFERENCE = 'a difference has seven fields and a sheet cell holds one value';
const NO_VALUE = 'it gives no value, it only changes a handle';

/** The spec of one signature, or the reason why a sheet cell cannot carry it. */
function classify(sig) {
  const params = [];
  const outs = [];
  for (const p of sig.params) {
    if (p.kind.startsWith('o:')) {
      if (p.kind === 'o:handle') return { reason: HANDLE };
      if (p.kind === 'o:difference') return { reason: DIFFERENCE };
      outs.push({ name: p.name, kind: OUT[p.kind] });
    } else if (p.kind === 'handle') {
      if (p.handle !== 'settings') return { reason: HANDLE };
      params.push({ name: 'settings', kind: 'settings', optional: true, at: params.length });
    } else if (p.kind === 'difference') {
      return { reason: DIFFERENCE };
    } else {
      const optional = (p.name === 'now' || p.name === 'today') && p.kind === 'datetime';
      params.push({ name: p.name, kind: IN[p.kind], optional, at: params.length });
    }
  }
  if (outs.length === 0) return { reason: NO_VALUE };
  // Excel wants the inputs that can be left out at the end; `at` is the place in the call of the package.
  params.sort((a, b) => Number(a.optional) - Number(b.optional));
  return { spec: { id: sig.c.replace('rm_datelogic_', '').toUpperCase(), export: sig.name, c: sig.c, params, outs } };
}

const classified = signatures.map((sig) => ({ sig, ...classify(sig) }));
const specs = classified.filter((c) => c.spec).map((c) => c.spec);

const pagePath = join(ROOT, 'docs', 'language-surface.md');
const page = readFileSync(pagePath, 'utf8');
const byC = new Map(classified.map((c) => [c.sig.c, c]));
const rustPath = new Map();
const newPage = page.split('\n').map((line) => {
  if (!line.startsWith('| `')) return line;
  const cells = line.slice(1, -1).split('|').map((c) => c.trim());
  const c = /^`(rm_datelogic_\w+)`$/.exec(cells[1] ?? '');
  if (!c || cells.length < 5 || !byC.has(c[1])) return line;
  const found = byC.get(c[1]);
  rustPath.set(c[1], cells[0].replaceAll('`', ''));
  cells[4] = found.spec ? 'yes' : (cells[4].startsWith('no:') ? cells[4] : `no: ${found.reason}`);
  return `| ${cells.join(' | ')} |`;
}).join('\n');

const NAMESPACE = 'RICEMATH.DATELOGIC';
const jsonType = { number: 'number', text: 'string', datetime: 'number', numbers: 'number', settings: 'string' };
const functionsJson = {
  allowCustomDataForDataTypeAny: false,
  functions: specs.map((s) => {
    const scalarOut = s.outs.length === 1 && !['numbers', 'dates'].includes(s.outs[0].kind);
    return {
      id: s.id,
      name: s.id,
      description: `Calls ${rustPath.get(s.c) ?? s.c} of the library. A date is an Excel date number.`,
      parameters: s.params.map((p) => ({
        name: p.name,
        description: p.kind === 'settings' ? 'Settings text, for example language=de;order=day-first. Can be left out.' : `${p.kind} (${p.optional ? 'can be left out' : 'needed'})`,
        type: jsonType[p.kind],
        dimensionality: p.kind === 'numbers' || (p.kind !== 'settings' && scalarOut) ? 'matrix' : 'scalar',
        ...(p.optional ? { optional: true } : {}),
      })),
      result: { dimensionality: scalarOut && !s.params.some((p) => ['number', 'text', 'datetime'].includes(p.kind)) ? 'scalar' : 'matrix' },
    };
  }),
};

const manifest = `<?xml version="1.0" encoding="UTF-8"?>
<OfficeApp xmlns="http://schemas.microsoft.com/office/appforoffice/1.1"
  xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
  xmlns:bt="http://schemas.microsoft.com/office/officeappbasictypes/1.0"
  xmlns:ov="http://schemas.microsoft.com/office/taskpaneappversionoverrides"
  xsi:type="TaskPaneApp">
  <Id>6b0c1f3e-52a4-4f0b-9d1e-0d2a7c5e8f41</Id>
  <Version>0.1.0.0</Version>
  <ProviderName>ricemath</ProviderName>
  <DefaultLocale>en-US</DefaultLocale>
  <DisplayName DefaultValue="RICEMATH.DATELOGIC"/>
  <Description DefaultValue="Date functions of the ricemath datelogic library."/>
  <Hosts>
    <Host Name="Workbook"/>
  </Hosts>
  <DefaultSettings>
    <SourceLocation DefaultValue="https://localhost:3000/taskpane.html"/>
  </DefaultSettings>
  <Permissions>ReadWriteDocument</Permissions>
  <VersionOverrides xmlns="http://schemas.microsoft.com/office/taskpaneappversionoverrides" xsi:type="VersionOverridesV1_0">
    <Hosts>
      <Host xsi:type="Workbook">
        <AllFormFactors>
          <ExtensionPoint xsi:type="CustomFunctions">
            <Script>
              <SourceLocation resid="Functions.Script.Url"/>
            </Script>
            <Page>
              <SourceLocation resid="Functions.Page.Url"/>
            </Page>
            <Metadata>
              <SourceLocation resid="Functions.Metadata.Url"/>
            </Metadata>
            <Namespace resid="Functions.Namespace"/>
          </ExtensionPoint>
        </AllFormFactors>
      </Host>
    </Hosts>
    <Resources>
      <bt:Urls>
        <bt:Url id="Functions.Script.Url" DefaultValue="https://localhost:3000/dist/register.js"/>
        <bt:Url id="Functions.Metadata.Url" DefaultValue="https://localhost:3000/functions.json"/>
        <bt:Url id="Functions.Page.Url" DefaultValue="https://localhost:3000/taskpane.html"/>
      </bt:Urls>
      <bt:ShortStrings>
        <bt:String id="Functions.Namespace" DefaultValue="${NAMESPACE}"/>
      </bt:ShortStrings>
    </Resources>
  </VersionOverrides>
</OfficeApp>
`;

const generatedTs = `// The functions that the Excel package carries. Written by tools/gen_excel.mjs; do not edit.
import type { FunctionSpec } from './model.js';

export const specs: readonly FunctionSpec[] = [
${specs.map((s) => `  ${JSON.stringify(s)},`).join('\n')}
];
`;

const WORDS = { number: 'a number', text: 'text', datetime: 'an Excel date number', numbers: 'a range of numbers', settings: 'settings text', dates: 'a column of date numbers' };
const inputText = (p) => `\`${p.name}\` (${WORDS[p.kind]}${p.optional ? ', can be left out' : ''})`;
const resultText = (outs) =>
  outs.length > 1
    ? `a row: ${outs.map((o) => `\`${o.name}\``).join(', ')}`
    : { numbers: 'a row of numbers', dates: 'a column of date numbers' }[outs[0].kind] ?? WORDS[outs[0].kind];
const table = [
  '| Function | Inputs | Result |',
  '| --- | --- | --- |',
  ...specs.map((s) => `| \`${NAMESPACE}.${s.id}\` | ${s.params.map(inputText).join(', ') || 'none'} | ${resultText(s.outs)} |`),
].join('\n');
const readmePath = join(ROOT, 'excel', 'README.md');
const readme = existsSync(readmePath)
  ? readFileSync(readmePath, 'utf8').replace(/(<!-- functions:start -->\n)[\s\S]*?(<!-- functions:end -->)/, `$1${table}\n$2`)
  : null;

const files = [
  ...(readme === null ? [] : [['excel/README.md', readme]]),
  ['excel/src/spec.generated.ts', generatedTs],
  ['excel/functions.json', `${JSON.stringify(functionsJson, null, 2)}\n`],
  ['excel/manifest.xml', manifest],
  ['docs/language-surface.md', newPage],
];
let stale = 0;
for (const [name, text] of files) {
  const path = join(ROOT, name);
  if (existsSync(path) && readFileSync(path, 'utf8') === text) continue;
  if (check) {
    console.error(`gen_excel: ${name} is not current: run node tools/gen_excel.mjs`);
    stale += 1;
  } else {
    writeFileSync(path, text);
  }
}
if (stale > 0) process.exit(1);
console.log(`gen_excel: ${specs.length} functions in ${NAMESPACE}${check ? ' (current)' : ''}`);
