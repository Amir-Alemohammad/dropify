import { FALLBACK_ERROR_MESSAGE } from "../constants/errors";

/** Readable text for any failure: an AppErrorPayload, an Error, a plain string or anything else. */
export function errorMessage(failure: unknown): string {
  if (typeof failure === "string" && failure.length > 0) {
    return failure;
  }
  if (typeof failure === "object" && failure !== null) {
    const { message } = failure as { message?: unknown };
    if (typeof message === "string" && message.length > 0) {
      return message;
    }
  }
  return FALLBACK_ERROR_MESSAGE;
}
