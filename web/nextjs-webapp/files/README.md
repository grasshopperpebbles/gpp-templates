# Next.js Web Application

A general-purpose Next.js app for tools, utilities and portals: App Router, Tailwind CSS, Radix UI, lucide-react, React Query, optional sign-in (`NEXT_PUBLIC_ENABLE_AUTH`) and an optional API client.

## Getting started

```bash
npm install
npm run dev        # http://localhost:3000
npm run build
npm run lint
npm run type-check
```

## Tests

`npm test` runs vitest once (jsdom, Testing Library, the `@` alias). Tests live next to the code as `src/**/*.test.ts(x)`; `src/lib/__tests__/utils.test.ts` is the example.

## Build folder (`NEXT_DIST_DIR`)

`next.config.js` builds into `process.env.NEXT_DIST_DIR`, or `.next` when it is unset. The GPP desktop host (`desktop/electron-next-host`) sets `NEXT_DIST_DIR=.next-desktop` so its own Next server never shares the website's `.next` folder. `eslint.config.mjs` ignores `.next-desktop/**` for the same reason; if you pick another folder name, add it to the lint ignores too.
