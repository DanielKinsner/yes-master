import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import { useModalDialogFocus } from "../hooks/useModalDialogFocus";
import { SMART_MATCH_COPY, replaceReferencesQuestion } from "../lib/smart-match";

// Smart Match, reusing a reference (2026-12-11, owner: decision brief 7b).
// The row's "Choose reference…" / "Change…" button opens a small menu when
// there is something to offer besides the file dialog: the last references
// picked on this computer, and "Use for every song". With nothing to offer
// it is the plain button it was, and opens the file dialog directly.

export interface ReferenceMenuItem {
  key: string;
  label: string;
  /// The full text, for hover, when the label may be shortened.
  title?: string;
  onSelect: () => void;
}

export interface ReferenceMenuGroup {
  /// A heading over the group ("Recent"); not a choice.
  label?: string;
  items: ReferenceMenuItem[];
}

const MENU_GAP = 4;
const VIEWPORT_MARGIN = 8;

/// Marks the menu and the question as part of the Smart Match widget, so the
/// Advanced popover does not read a click or focus inside them as "outside".
export const SMART_MATCH_OVERLAY_ATTRIBUTE = "data-smart-match-overlay";

export function ReferenceMenuButton({
  className,
  children,
  disabled,
  onChooseFile,
  groups,
}: {
  className: string;
  children: ReactNode;
  disabled?: boolean;
  /// The file dialog: the button's own action, and the menu's first item.
  onChooseFile: () => void;
  /// What else to offer. Empty groups are dropped; with none left the
  /// button opens the file dialog directly.
  groups: readonly ReferenceMenuGroup[];
}) {
  const [open, setOpen] = useState(false);
  const buttonRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const offered = groups.filter((group) => group.items.length > 0);
  const hasMenu = offered.length > 0;
  const shown = open && hasMenu && !disabled;
  const all: ReferenceMenuGroup[] = [
    { items: [{ key: "choose-file", label: SMART_MATCH_COPY.chooseFile, onSelect: onChooseFile }] },
    ...offered,
  ];

  const items = () =>
    Array.from(menuRef.current?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]') ?? []);

  // Inside the window: under the button when it fits, else above it.
  useLayoutEffect(() => {
    if (!shown) return;
    const menu = menuRef.current;
    const button = buttonRef.current;
    if (!menu || !button) return;
    const r = button.getBoundingClientRect();
    if (r.width === 0 && r.height === 0) return; // no layout (tests)
    const viewWidth = document.documentElement.clientWidth || window.innerWidth;
    const viewHeight = document.documentElement.clientHeight || window.innerHeight;
    const width = menu.offsetWidth;
    const height = menu.offsetHeight;
    const below = viewHeight - r.bottom - MENU_GAP - VIEWPORT_MARGIN;
    const above = r.top - MENU_GAP - VIEWPORT_MARGIN;
    const placeBelow = height <= below || below >= above;
    const room = Math.max(0, placeBelow ? below : above);
    if (height > room) menu.style.maxHeight = `${Math.floor(room)}px`;
    const shownHeight = Math.min(height, room);
    const left = Math.max(VIEWPORT_MARGIN, Math.min(r.left, viewWidth - VIEWPORT_MARGIN - width));
    menu.style.left = `${Math.round(left)}px`;
    menu.style.top = `${Math.round(placeBelow ? r.bottom + MENU_GAP : r.top - MENU_GAP - shownHeight)}px`;
    menu.dataset.placement = placeBelow ? "below" : "above";
  }, [shown]);

  // Opening puts focus on the first choice.
  useEffect(() => {
    if (shown) items()[0]?.focus();
  }, [shown]);

  // A click anywhere else closes it; so does the window moving under it.
  useEffect(() => {
    if (!shown) return;
    const onDown = (event: Event) => {
      const target = event.target as Node;
      if (buttonRef.current?.contains(target) || menuRef.current?.contains(target)) return;
      setOpen(false);
    };
    const close = () => setOpen(false);
    window.addEventListener("pointerdown", onDown);
    window.addEventListener("resize", close);
    return () => {
      window.removeEventListener("pointerdown", onDown);
      window.removeEventListener("resize", close);
    };
  }, [shown]);

  const closeToButton = () => {
    setOpen(false);
    buttonRef.current?.focus();
  };

  const choose = (item: ReferenceMenuItem) => {
    // Focus goes back to the button first, so whatever the choice opens (the
    // file dialog, the question) returns focus there when it closes.
    closeToButton();
    item.onSelect();
  };

  // Arrow keys move, Home and End jump, Escape and Tab close. Enter and Space
  // are the buttons' own. All of them stop here: the app's transport
  // shortcuts (Space plays, the arrows seek) never see a key meant for the
  // menu, and the Advanced popover does not close on the menu's Escape.
  const onMenuKey = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const list = items();
    const index = list.indexOf(document.activeElement as HTMLButtonElement);
    const move = (next: number) => {
      event.preventDefault();
      event.stopPropagation();
      list[(next + list.length) % list.length]?.focus();
    };
    switch (event.key) {
      case "ArrowDown":
        return move(index + 1);
      case "ArrowUp":
        return move(index - 1);
      case "Home":
        return move(0);
      case "End":
        return move(list.length - 1);
      case "Escape":
      case "Tab":
        event.preventDefault();
        event.stopPropagation();
        return closeToButton();
      case "ArrowLeft":
      case "ArrowRight":
      case " ":
      case "Enter":
        return event.stopPropagation();
      default:
        return undefined;
    }
  };

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        className={className}
        disabled={disabled}
        aria-haspopup={hasMenu ? "menu" : undefined}
        aria-expanded={hasMenu ? shown : undefined}
        onClick={() => (hasMenu ? setOpen((was) => !was) : onChooseFile())}
        onKeyDown={(event) => {
          // Down opens the menu, as menu buttons do, without seeking.
          if (hasMenu && !shown && event.key === "ArrowDown") {
            event.preventDefault();
            event.stopPropagation();
            setOpen(true);
          }
        }}
      >
        {children}
      </button>
      {shown &&
        createPortal(
          <div
            ref={menuRef}
            className="smart-match-menu"
            role="menu"
            aria-label={SMART_MATCH_COPY.menuLabel}
            {...{ [SMART_MATCH_OVERLAY_ATTRIBUTE]: "" }}
            onKeyDown={onMenuKey}
            onKeyUp={(event) => {
              if (event.key === " " || event.key === "Enter") event.stopPropagation();
            }}
          >
            {all.map((group, g) => (
              <div
                key={group.label ?? `group-${g}`}
                className="smart-match-menu-group"
                role="group"
                aria-label={group.label}
              >
                {group.label && (
                  <div className="smart-match-menu-label" aria-hidden="true">
                    {group.label}
                  </div>
                )}
                {group.items.map((item) => (
                  <button
                    key={item.key}
                    type="button"
                    role="menuitem"
                    tabIndex={-1}
                    className="smart-match-menu-item"
                    title={item.title}
                    onClick={() => choose(item)}
                  >
                    {item.label}
                  </button>
                ))}
              </div>
            ))}
          </div>,
          document.body,
        )}
    </>
  );
}

/// Asked before "Use for every song" replaces a reference another song
/// already has. Cancel, Escape and the backdrop change nothing. Focus
/// behaves as in the app's other dialogs (useModalDialogFocus).
export function ReplaceReferencesDialog({
  name,
  count,
  onReplace,
  onCancel,
}: {
  /// The reference being copied.
  name: string;
  /// How many other songs already have a reference.
  count: number;
  onReplace: () => void;
  onCancel: () => void;
}) {
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const restoreFocus = useModalDialogFocus(dialogRef, () => cancel());
  const cancel = () => {
    onCancel();
    restoreFocus();
  };
  const replace = () => {
    onReplace();
    restoreFocus();
  };
  return createPortal(
    <div
      ref={dialogRef}
      tabIndex={-1}
      className="modal-scrim"
      role="dialog"
      aria-modal="true"
      aria-label={SMART_MATCH_COPY.useForEverySong}
      {...{ [SMART_MATCH_OVERLAY_ATTRIBUTE]: "" }}
      onClick={(event) => {
        if (event.target === event.currentTarget) cancel();
      }}
      // Keys typed in the question stay in it: Space must not play, and
      // Escape cancels the question only, not the Advanced popover under it
      // (handled here, so the shared window listener never sees it twice).
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          cancel();
        } else if (event.key === " " || event.key.startsWith("Arrow")) {
          event.stopPropagation();
        }
      }}
    >
      <div className="modal-card">
        <h2 className="modal-title">{SMART_MATCH_COPY.useForEverySong}</h2>
        <p className="modal-body">{replaceReferencesQuestion(count, name)}</p>
        <div className="modal-actions">
          <button type="button" className="ghost-btn" onClick={cancel}>
            {SMART_MATCH_COPY.replaceCancel}
          </button>
          <button type="button" className="primary" onClick={replace}>
            {SMART_MATCH_COPY.replaceConfirm}
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
