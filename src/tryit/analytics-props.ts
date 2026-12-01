/// What the website demo may say about a visitor's file in analytics
/// (beta-fix S13): fixed categories and numbers, never free text.
///
/// The demo used to send `file.name.split(".").pop()` as the format, which is
/// the whole lowercased file name when the name has no dot, and the first 80
/// characters of a raw error message, which can repeat a file name or a
/// browser decoder's text.

/// The extensions the demo's file picker offers, in its order.
export const DEMO_FILE_EXTENSIONS = ["wav", "mp3", "flac", "m4a", "aac", "ogg", "aif", "aiff"] as const;

/// The picker's `accept` attribute, built from the same list.
export const DEMO_FILE_ACCEPT = ["audio/*", ...DEMO_FILE_EXTENSIONS.map((e) => `.${e}`)].join(",");

/// One of the supported extensions, or "unknown". Never any other part of
/// the name.
export function fileFormatCategory(fileName: string): string {
  const dot = fileName.lastIndexOf(".");
  if (dot < 0) return "unknown";
  const extension = fileName.slice(dot + 1).toLowerCase();
  return (DEMO_FILE_EXTENSIONS as readonly string[]).includes(extension) ? extension : "unknown";
}

/// Which step of loading failed. Chosen by where the failure happened, not
/// by reading the message.
export type LoadErrorReason = "decode" | "channels" | "too_short" | "analysis" | "timeout";
