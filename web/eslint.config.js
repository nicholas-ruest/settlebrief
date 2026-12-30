import tseslint from 'typescript-eslint';

export default tseslint.config({ ignores: ['dist', 'src/pkg'] }, ...tseslint.configs.recommended);
