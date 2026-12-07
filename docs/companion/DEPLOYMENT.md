# Cloudflare R2 deployment setup

1. Create an R2 bucket for the BaoBaB companion static site.
2. Enable a custom domain for the bucket in Cloudflare and confirm HTTPS works.
3. Create an R2 S3-compatible API token scoped to this bucket with Object Read & Write permission.
4. In GitHub repository Settings -> Secrets and variables -> Actions, add:
   - `CF_ACCOUNT_ID`
   - `CF_R2_BUCKET`
   - `CF_R2_ACCESS_KEY_ID`
   - `CF_R2_SECRET_ACCESS_KEY`
5. Push a change under `companion/web/` to `main`, or manually run the Vue companion workflow.
6. Check the workflow's test, build and R2 sync steps, then visit the configured custom domain.

The workflow runs `npm test`, `npm run build`, and syncs only the generated `dist/` directory. Without all four secrets, deployment is skipped; the build still runs.

The site is static. Web Serial requires the custom domain to be a secure context (HTTPS). The browser still asks the user to select the USB serial port and grant permission.
