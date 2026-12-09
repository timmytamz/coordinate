import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { SignedOutApp } from "../../src/account/SignedOutApp";
import type { Extensions, SignInOptionProps } from "../../src/extensions/extension.types";
import { ExtensionsContext } from "../../src/extensions/extensionsContext";
import { EXTENSIONS } from "../../src/extensions/none";

function anExtensionWithSignInOption(option: (props: SignInOptionProps) => React.ReactNode): Extensions {
  return { ...EXTENSIONS, signInOptions: [option] };
}

function openSignedOut(extensions: Extensions) {
  return render(<ExtensionsContext.Provider value={extensions}><SignedOutApp onSignedIn={() => {}} /></ExtensionsContext.Provider>);
}

describe("signing in on a copy with no extra sign-in options", () => {
  it("shows the email and password form with nothing above it", () => {
    // Act
    openSignedOut(EXTENSIONS);

    // Assert
    expect(screen.getByLabelText("Email")).toBeInTheDocument();
    expect(screen.queryByText("or")).not.toBeInTheDocument();
  });
});

describe("signing in on a copy whose extension adds a sign-in option", () => {
  it("shows the extra option above the email form, split off by 'or'", () => {
    // Act
    openSignedOut(anExtensionWithSignInOption(() => <button type="button">Continue with Elsewhere</button>));

    // Assert
    expect(screen.getByRole("button", { name: "Continue with Elsewhere" })).toBeInTheDocument();
    expect(screen.getByText("or")).toBeInTheDocument();
  });

  it("shows the extra option on the make-an-account page too, telling it which page it is on", async () => {
    // Arrange
    openSignedOut(anExtensionWithSignInOption(({ isMakingAnAccount }) => <button type="button">{isMakingAnAccount ? "Sign up with Elsewhere" : "Continue with Elsewhere"}</button>));

    // Act
    await userEvent.click(screen.getByRole("link", { name: "Make an account" }));

    // Assert
    expect(screen.getByRole("button", { name: "Sign up with Elsewhere" })).toBeInTheDocument();
  });

  it("lets the option show its own screen in place of the sign-in page", async () => {
    // Arrange
    openSignedOut(anExtensionWithSignInOption(({ onShowScreen }) => <button type="button" onClick={() => onShowScreen(<h1>Link your account</h1>)}>Continue with Elsewhere</button>));

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Continue with Elsewhere" }));

    // Assert
    expect(screen.getByRole("heading", { name: "Link your account" })).toBeInTheDocument();
    expect(screen.queryByLabelText("Email")).not.toBeInTheDocument();
  });

  it("asks for the two-step code when the option says one is needed", async () => {
    // Arrange
    openSignedOut(anExtensionWithSignInOption(({ onCodeNeeded }) => <button type="button" onClick={() => onCodeNeeded("waiting-sign-in")}>Continue with Elsewhere</button>));

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Continue with Elsewhere" }));

    // Assert
    expect(screen.getByRole("heading", { name: "Enter your code" })).toBeInTheDocument();
  });

  it("shows a new account's recovery code when the option made one", async () => {
    // Arrange
    openSignedOut(anExtensionWithSignInOption(({ onRecoveryCode }) => <button type="button" onClick={() => onRecoveryCode("ABCD-EFGH-JKLM")}>Continue with Elsewhere</button>));

    // Act
    await userEvent.click(screen.getByRole("button", { name: "Continue with Elsewhere" }));

    // Assert
    expect(screen.getByText("ABCD-EFGH-JKLM")).toBeInTheDocument();
  });
});
