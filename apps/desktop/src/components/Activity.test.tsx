import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ActivityLine, Elapsed } from "./Activity";

describe("Activity", () => {
  it("renders elapsed time without throwing", () => {
    const html = renderToStaticMarkup(<Elapsed since={Date.now() - 5_000} />);
    expect(html).toMatch(/\d+ s/);
  });

  it("renders ActivityLine status, waiting state and retry tooltip", () => {
    const now = Date.now();
    const waiting = renderToStaticMarkup(
      <ActivityLine
        providerName="Claude"
        waitingForUser={true}
        activity={{
          sessionId: "s1",
          turnId: "t1",
          phase: "tool",
          detail: "shell.exec",
          callId: "c1",
          since: now - 2_000,
          lastAt: now,
        }}
      />,
    );
    expect(waiting).toContain('role="status"');
    expect(waiting).toContain("activity-line waiting");
    expect(waiting).toContain("Claude");

    const retrying = renderToStaticMarkup(
      <ActivityLine
        providerName="OpenAI"
        waitingForUser={false}
        activity={{
          sessionId: "s2",
          turnId: "t2",
          phase: "retrying",
          detail: "HTTP 429",
          callId: null,
          since: now - 1_000,
          lastAt: now,
        }}
      />,
    );
    expect(retrying).toContain('title="HTTP 429"');
    expect(retrying).toContain("OpenAI");
  });
});
