import { Elysia, t } from "elysia";
import { CloudflareAdapter } from "elysia/adapter/cloudflare-worker";

const statusByCode = {
  VALIDATION: 400,
  PARSE: 400,
  INVALID_COOKIE_SIGNATURE: 400,
  INVALID_FILE_TYPE: 400,
  NOT_FOUND: 404,
  INTERNAL_SERVER_ERROR: 500,
  UNKNOWN: 500,
} as const;

type ErrorCode = keyof typeof statusByCode;

const isKnownCode = (code: string): code is ErrorCode => code in statusByCode;

const messageOf = (error: unknown): string => {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return "Unknown error";
};

export default new Elysia({ adapter: CloudflareAdapter })
  // Without this, a thrown handler error becomes an opaque worker response and
  // never reaches the logs, so failures are invisible in production.
  .onError(({ code, error, path, request, set }) => {
    const resolvedCode: ErrorCode = isKnownCode(code) ? code : "UNKNOWN";
    const status = statusByCode[resolvedCode];
    set.status = status;

    if (status >= 500) {
      console.error(`${request.method} ${path} failed [${resolvedCode}]`, error);

      return {
        error: {
          code: resolvedCode,
          // Server-side details stay in the logs.
          message: "Internal server error",
        },
      };
    }

    return { error: { code: resolvedCode, message: messageOf(error) } };
  })
  .get("/", () => ({ status: "ok" }))
  .get("/health", () => ({ healthy: true, timestamp: new Date().toISOString() }))
  .post(
    "/echo",
    ({ body }) => body,
    {
      body: t.Object({ message: t.String() }),
    }
  )
  // .compile() is required, it triggers AoT compilation at startup
  .compile();
