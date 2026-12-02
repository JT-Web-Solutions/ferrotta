import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // The admin writes the files in `content`, so their layout is its business.
        ignorePatterns: ['**/*.md', 'resources/views/**', 'content/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            // The admin, and the stylesheet and script of the site's own pages.
            input: ['resources/js/app.tsx', 'resources/css/site.css', 'resources/js/site.ts'],
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: 'crust.test',
        }),
        inertia(),
        react(),
        tailwindcss(),
        wgslVitePlugin(),
    ]),
    server: {
        host: 'crust.test',
        // The app writes to storage/ and content/, and Cargo to target/: none is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/content/**', '**/target/**'] },
    },
});
