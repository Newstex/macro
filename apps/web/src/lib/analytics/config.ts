/**
 * Build-time identifiers for the third-party analytics providers (Google
 * Analytics, Google Tag Manager, Google Ads, Meta Pixel).
 *
 * Every id is **absent by default**. A build that does not set them — any
 * self-hosted deployment, `cargo x stack up`, a fork's CI — loads no Google or
 * Meta script and sends nothing to either vendor. Macro's own deploys inject
 * the ids in CI; see `tooling/xtask/crates/xtask_workflows/src/workflows/deploy_web_app.rs`
 * (the generator for `.github/workflows/deploy_web_app.yml`).
 *
 * This matches how PostHog is already gated: no `VITE_POSTHOG_API_KEY`, no
 * PostHog. Do not reintroduce a hardcoded fallback — a self-hosted instance
 * would then report its users' page views and email addresses into Macro's
 * analytics properties.
 *
 * Read as literal `import.meta.env.VITE_*` member expressions on purpose: Vite
 * substitutes those textually at build time, so a dynamic
 * `import.meta.env[key]` lookup comes back `undefined` in a production bundle
 * (same reason `VITE_ENABLE_REMINDERS` is read statically in `featureFlags.ts`).
 */

/** Treat unset, empty, and whitespace-only the same — CI passes `''` for an unconfigured secret. */
function configured(value: string | undefined): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

/** GA4 measurement id, e.g. `G-XXXXXXXXXX`. */
export const GA_MEASUREMENT_ID = configured(
  import.meta.env.VITE_GA_MEASUREMENT_ID
);

/** Google Tag Manager container id, e.g. `GTM-XXXXXXX`. */
export const GTM_CONTAINER_ID = configured(
  import.meta.env.VITE_GTM_CONTAINER_ID
);

/** Google Ads account id (the `AW-...` prefix used by conversion `send_to`). */
export const GOOGLE_ADS_ID = configured(import.meta.env.VITE_GOOGLE_ADS_ID);

/** Meta Pixel id. */
export const META_PIXEL_ID = configured(import.meta.env.VITE_META_PIXEL_ID);

/**
 * Whether `gtag` will exist at runtime. One `gtag.js` load serves both GA4 and
 * Google Ads, so either id is enough to bootstrap it.
 */
export const GTAG_ENABLED =
  GA_MEASUREMENT_ID !== undefined || GOOGLE_ADS_ID !== undefined;

/** Whether `fbq` will exist at runtime. */
export const META_PIXEL_ENABLED = META_PIXEL_ID !== undefined;
