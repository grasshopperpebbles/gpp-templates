import { describe, expect, it } from "vitest";
import { cn } from "@/lib/utils";

describe("cn", () => {
  it("joins classes, drops falsy ones and lets the later Tailwind class win", () => {
    expect(cn("px-2 py-1", false && "hidden", undefined, "px-4")).toBe("py-1 px-4");
  });
});
