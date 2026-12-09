import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { Extensions, SignedInGateProps } from "../../src/extensions/extension.types";
import { ExtensionsContext } from "../../src/extensions/extensionsContext";
import { ExtraSignedInGate } from "../../src/extensions/ExtraSignedInGate";
import { EXTENSIONS } from "../../src/extensions/none";

function anExtensionWithGate(gate: (props: SignedInGateProps) => React.ReactNode): Extensions {
  return { ...EXTENSIONS, signedInGate: gate };
}

function openSignedIn(extensions: Extensions, onSignOut = () => {}) {
  return render(
    <ExtensionsContext.Provider value={extensions}>
      <ExtraSignedInGate name="Alex" email="alex@example.com" onSignOut={onSignOut}><h1>Today</h1></ExtraSignedInGate>
    </ExtensionsContext.Provider>,
  );
}

describe("opening the app on a copy with no gate", () => {
  it("goes straight to the app", () => {
    // Act
    openSignedIn(EXTENSIONS);

    // Assert
    expect(screen.getByRole("heading", { name: "Today" })).toBeInTheDocument();
  });
});

describe("opening the app on a copy whose extension holds people at a gate", () => {
  it("shows the gate's own screen in place of the app, telling it who is signed in", () => {
    // Act
    openSignedIn(anExtensionWithGate(({ email }) => <h1>Check {email}</h1>));

    // Assert
    expect(screen.getByRole("heading", { name: "Check alex@example.com" })).toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: "Today" })).not.toBeInTheDocument();
  });

  it("opens the app once the gate lets the person through", () => {
    // Act
    openSignedIn(anExtensionWithGate(({ children }) => <>{children}</>));

    // Assert
    expect(screen.getByRole("heading", { name: "Today" })).toBeInTheDocument();
  });

  it("lets the gate sign the person out", async () => {
    // Arrange
    const onSignOut = vi.fn();
    openSignedIn(anExtensionWithGate(({ onSignOut }) => <button type="button" onClick={onSignOut}>Sign out</button>), onSignOut);

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Sign out" }));

    // Assert
    expect(onSignOut).toHaveBeenCalledOnce();
  });
});
