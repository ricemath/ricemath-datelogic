// eslint 9 configuration. typescript-eslint is in the tool folder of the computer (RICEMATH_JS_TOOLS),
// not in this repository, so it is loaded from there with createRequire.
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), '.local', 'share', 'ricemath-js-tools');
const require = createRequire(join(tools, 'package.json'));
const tseslint = require('typescript-eslint');

export default tseslint.config(
  { ignores: ['dist/**', 'src/spec.generated.ts', 'test/**'] },
  ...tseslint.configs.strict,
  {
    files: ['src/**/*.ts'],
    languageOptions: { parserOptions: { project: './tsconfig.json', tsconfigRootDir: import.meta.dirname } },
    rules: { eqeqeq: 'error', 'no-var': 'error', 'prefer-const': 'error' },
  },
);
