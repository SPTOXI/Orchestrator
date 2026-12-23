import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ErrorBoundary } from "./ErrorBoundary";

describe("ErrorBoundary", () => {
  it("renders children when there is no error", () => {
    const html = renderToStaticMarkup(
      <ErrorBoundary>
        <span>ok</span>
      </ErrorBoundary>,
    );
    expect(html).toContain("ok");
  });

  it("captures errors and renders the recovery UI", () => {
    const derived = ErrorBoundary.getDerivedStateFromError(new Error("boom"));
    expect(derived.error?.message).toBe("boom");

    const instance = new ErrorBoundary({ children: null });
    instance.state = derived;
    const html = renderToStaticMarkup(<>{instance.render()}</>);
    expect(html).toContain("A interface encontrou um erro");
    expect(html).toContain("boom");
    expect(html).toContain("Recarregar interface");
  });
});
