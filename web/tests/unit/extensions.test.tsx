import { render, screen } from "@testing-library/react";
import { Sidebar } from "../../src/app/Sidebar";
import { QuickAddProvider } from "../../src/quickAdd/QuickAddProvider";
import { SearchProvider } from "../../src/search/SearchProvider";
import { BrandBadge } from "../../src/extensions/BrandBadge";
import { ExtraFrame } from "../../src/extensions/ExtraFrame";
import type { Extensions } from "../../src/extensions/extension.types";
import { ExtensionsContext } from "../../src/extensions/extensionsContext";
import { ExtraAccountMenuItems } from "../../src/extensions/ExtraAccountMenuItems";
import { ExtraNotices } from "../../src/extensions/ExtraNotices";
import { ExtraPanels } from "../../src/extensions/ExtraPanels";
import { EXTENSIONS } from "../../src/extensions/none";
import { placeForPath } from "../../src/navigation/places";
import { HouseIcon } from "../../src/ui/Icons";

const EXTRA_PLACE = { path: "/extra", label: "Extra page", shortLabel: "Extra", icon: HouseIcon };

function anExtension(): Extensions {
  return {
    pages: [{ place: EXTRA_PLACE, page: () => <p>An extra page</p> }],
    accountMenuItems: [({ onFollow }) => <button onClick={onFollow}>An extra menu item</button>],
    todayNotices: [() => <p>An extra notice</p>],
    panelsOn: { "/shopping": [() => <section aria-label="An extra panel" />] },
    brandBadge: () => <span>Extra badge</span>,
    frame: () => <div role="note">Around every page</div>,
  };
}

function renderWith(extensions: Extensions, children: React.ReactNode) {
  return render(<ExtensionsContext.Provider value={extensions}>{children}</ExtensionsContext.Provider>);
}

describe("a copy of Coordinate with no extensions", () => {
  it("adds nothing to the pages", () => {
    // Arrange
    const { container } = renderWith(EXTENSIONS, (
      <>
        <BrandBadge />
        <ExtraFrame />
        <ExtraNotices />
        <ExtraPanels path="/shopping" />
        <ExtraAccountMenuItems onFollow={() => {}} />
      </>
    ));

    // Assert
    expect(container).toBeEmptyDOMElement();
  });

  it("opens Today for an address only an extension would know", () => {
    // Act
    const place = placeForPath("/extra");

    // Assert
    expect(place.label).toBe("Today");
  });
});

describe("a copy of Coordinate built with an extension", () => {
  it("shows the extension's badge beside the Coordinate name in the sidebar", () => {
    // Act
    renderWith(anExtension(), <QuickAddProvider><SearchProvider><Sidebar currentPath="/" footer={null}>{null}</Sidebar></SearchProvider></QuickAddProvider>);

    // Assert
    expect(screen.getByText("Extra badge")).toBeInTheDocument();
  });

  it("shows the extension's notices, panels and menu items where they belong", () => {
    // Act
    renderWith(anExtension(), (
      <>
        <ExtraNotices />
        <ExtraPanels path="/shopping" />
        <ExtraPanels path="/chores" />
        <ExtraAccountMenuItems onFollow={() => {}} />
      </>
    ));

    // Assert
    expect(screen.getByText("An extra notice")).toBeInTheDocument();
    expect(screen.getAllByRole("region", { name: "An extra panel" })).toHaveLength(1);
    expect(screen.getByRole("button", { name: "An extra menu item" })).toBeInTheDocument();
  });

  it("draws the extension's frame around every page", () => {
    // Act
    renderWith(anExtension(), <ExtraFrame />);

    // Assert
    expect(screen.getByRole("note")).toHaveTextContent("Around every page");
  });

  it("opens the extension's own page at its address", () => {
    // Act
    const place = placeForPath("/extra", anExtension().pages.map((extra) => extra.place));

    // Assert
    expect(place.label).toBe("Extra page");
  });
});
