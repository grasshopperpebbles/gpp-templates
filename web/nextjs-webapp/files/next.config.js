/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  // A second dev server (the desktop app) builds into its own folder so it never shares the website's `.next`.
  // Keep that folder in the lint ignores too (eslint.config.mjs).
  distDir: process.env.NEXT_DIST_DIR || ".next",
};

module.exports = nextConfig;
