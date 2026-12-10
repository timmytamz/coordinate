import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { SignedOutApp } from "../../src/account/SignedOutApp";
import type { Extensions } from "../../src/extensions/extension.types";
import { ExtensionsContext } from "../../src/extensions/extensionsContext";
import { EXTENSIONS } from "../../src/extensions/none";

const withFooter: Extensions = { ...EXTENSIONS, signedOutFooter: () => <p>© Someone · ABN 1</p> };

function openSignedOut(extensions: Extensions) {
  return render(<ExtensionsContext.Provider value={extensions}><SignedOutApp onSignedIn={() => {}} /></ExtensionsContext.Provider>);
}

describe("the foot of the signed-out pages", () => {
  it("shows nothing extra on a copy with no extension", () => {
    // Act
    openSignedOut(EXTENSIONS);

    // Assert
    expect(screen.queryByRole("contentinfo")).not.toBeInTheDocument();
  });

  it("shows the extension's footer under the sign-in page", () => {
    // Act
    openSignedOut(withFooter);

    // Assert
    expect(screen.getByRole("contentinfo")).toHaveTextContent("© Someone · ABN 1");
  });

  it("shows the same footer on the make-an-account and forgot-password pages", async () => {
    // Arrange
    openSignedOut(withFooter);

    // Act
    await userEvent.click(screen.getByRole("link", { name: "Make an account" }));
    const onSignUp = screen.getByRole("contentinfo").textContent;
    await userEvent.click(screen.getByRole("link", { name: /sign in/i }));
    await userEvent.click(screen.getByRole("link", { name: "Forgot password?" }));

    // Assert
    expect(onSignUp).toContain("© Someone · ABN 1");
    expect(screen.getByRole("contentinfo")).toHaveTextContent("© Someone · ABN 1");
  });
});
