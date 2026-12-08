// Project basics B3 (owner-approved 2026-12-01): the window title names the
// open project and says whether it is saved.
import { describe, expect, it } from "vitest";

import { projectName, windowTitle } from "./project-title";

describe("window title (project basics B3)", () => {
  it("the empty app is just the app name", () => {
    expect(windowTitle({ file: null, hasTracks: false, unsaved: false })).toBe("YES Master");
  });

  it("a project with tracks but no file is Untitled, and unsaved", () => {
    expect(windowTitle({ file: null, hasTracks: true, unsaved: true })).toBe(
      "• Untitled — YES Master",
    );
  });

  it("a saved project shows its file name without .ams.json", () => {
    expect(
      windowTitle({ file: "C:\\Projects\\My Song.ams.json", hasTracks: true, unsaved: false }),
    ).toBe("My Song — YES Master");
  });

  it("an unsaved project with a file gets the dot in front of its name", () => {
    expect(
      windowTitle({ file: "/Users/dan/Projects/My Song.ams.json", hasTracks: true, unsaved: true }),
    ).toBe("• My Song — YES Master");
  });

  it("names: .ams.json and .json are dropped, any other name is kept whole", () => {
    expect(projectName("C:/p/album.AMS.JSON")).toBe("album");
    expect(projectName("C:/p/album.json")).toBe("album");
    expect(projectName("C:/p/album.v2")).toBe("album.v2");
    expect(projectName(null)).toBe("Untitled");
  });
});
