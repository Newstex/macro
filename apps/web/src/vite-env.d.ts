interface ImportMetaEnv {
  readonly __APP_VERSION__: string;
  readonly __LOCAL_JWT__: string;
  readonly __GIT_BRANCH__: string;

  readonly VITE_SEGMENT_WRITE_KEY: string;
  readonly VITE_POSTHOG_API_KEY: string;

  // Third-party analytics ids. All optional: unset => that provider is never
  // loaded. See src/lib/analytics/config.ts.
  readonly VITE_GA_MEASUREMENT_ID?: string;
  readonly VITE_GTM_CONTAINER_ID?: string;
  readonly VITE_GOOGLE_ADS_ID?: string;
  readonly VITE_META_PIXEL_ID?: string;

  // Backend origin overrides for self-hosted / single-origin deployments.
  // See src/lib/core/constant/servers.ts.
  readonly VITE_BACKEND_ORIGIN?: string;
  readonly VITE_LOCAL_BACKEND_ORIGIN?: string;
  readonly VITE_AUTH_LOGOUT_URL?: string;

  readonly VITE_OTEL_EXPORTER_URL?: string;
  readonly VITE_OTEL_ENV?: string;
  readonly VITE_ENABLE_BROWSER_OTEL?: string;
  readonly VITE_ENABLE_REMINDERS?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
