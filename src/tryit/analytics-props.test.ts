import { describe, expect, it } from "vitest";
import { DEMO_FILE_ACCEPT, fileFormatCategory } from "./analytics-props";

describe("demo analytics never carry a file name (beta-fix S13)", () => {
  it("reports a supported extension, lower-cased", () => {
    expect(fileFormatCategory("Song.WAV")).toBe("wav");
    expect(fileFormatCategory("mix.final.v2.mp3")).toBe("mp3");
    expect(fileFormatCategory("take.aiff")).toBe("aiff");
  });

  it("reports unknown for anything else, never part of the name", () => {
    for (const name of ["My Unreleased Song", "notes.txt", "track.", "archive.tar.gz", "secret.WAVX"]) {
      expect(fileFormatCategory(name)).toBe("unknown");
    }
  });

  it("keeps the picker's accepted types exactly as before", () => {
    expect(DEMO_FILE_ACCEPT).toBe("audio/*,.wav,.mp3,.flac,.m4a,.aac,.ogg,.aif,.aiff");
  });
});
