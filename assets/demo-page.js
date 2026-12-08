// Page glue for the toolkit demo page (DEMO_SHELL loads this as demo-page.js):
// opens/closes NavDropdown and Modal components, switches the CodeTabs stack,
// and copies CodeBlock and CodeTabs snippets to the clipboard. AccordionItem needs none of this -- native <details>
// handles itself.
//
// Same division of labor as the design-system page's swatch click-to-copy: the
// component markup is real eona-x.eu-derived HTML rendered by Yew, this is just
// the interaction wiring, because every component in the toolkit is
// presentational and ships no event handlers of its own.
(function () {
  document.querySelectorAll("[data-dropdown-trigger]").forEach(function (trigger) {
    var id = trigger.getAttribute("data-dropdown-trigger");
    var panel = document.getElementById(id);
    if (!panel) return;
    trigger.addEventListener("click", function () {
      var open = trigger.getAttribute("aria-expanded") === "true";
      trigger.setAttribute("aria-expanded", String(!open));
      if (open) {
        panel.setAttribute("inert", "");
      } else {
        panel.removeAttribute("inert");
      }
    });
  });

  document.querySelectorAll(".submenu-close[data-close]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var id = btn.getAttribute("data-close");
      var panel = document.getElementById(id);
      var trigger = document.querySelector('[data-dropdown-trigger="' + id + '"]');
      if (panel) panel.setAttribute("inert", "");
      if (trigger) trigger.setAttribute("aria-expanded", "false");
    });
  });

  document.querySelectorAll("[data-open-modal]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var modal = document.getElementById(btn.getAttribute("data-open-modal"));
      if (modal) modal.removeAttribute("inert");
    });
  });

  document.querySelectorAll("[data-close-modal]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var modal = document.getElementById(btn.getAttribute("data-close-modal"));
      if (modal) modal.setAttribute("inert", "");
    });
  });

  // CodeTabs: YEW | SVELTE | REACT over one code block.
  //
  // The markup ships with the tablist `hidden` (a block without this script is a
  // plain Yew snippet), so unhiding it is what turns the tabs on. WAI-ARIA tabs
  // pattern with automatic activation: roving tabindex, arrows, Home and End.
  // The selection is one for the whole page -- picking SVELTE in one block shows
  // the Svelte version in every block -- and is remembered across visits.
  var STACKS = ["yew", "svelte", "react"];
  var STACK_KEY = "eona-ui-toolkit:stack";

  function storedStack() {
    try {
      var value = window.localStorage.getItem(STACK_KEY);
      return STACKS.indexOf(value) >= 0 ? value : "yew";
    } catch (e) {
      return "yew";
    }
  }

  function rememberStack(stack) {
    try {
      window.localStorage.setItem(STACK_KEY, stack);
    } catch (e) {}
  }

  function selectStack(stack) {
    document.querySelectorAll(".code-tabs").forEach(function (block) {
      block.querySelectorAll('[role="tab"]').forEach(function (tab) {
        var on = tab.getAttribute("data-stack") === stack;
        tab.setAttribute("aria-selected", String(on));
        tab.setAttribute("tabindex", on ? "0" : "-1");
      });
      var hasCode = false;
      block.querySelectorAll('[role="tabpanel"]').forEach(function (panel) {
        var on = panel.getAttribute("data-stack") === stack;
        panel.hidden = !on;
        if (on) hasCode = !!panel.querySelector("code");
      });
      // An Unavailable panel has nothing to copy.
      var copy = block.querySelector(".code-block-copy");
      if (!copy) return;
      if (hasCode) {
        copy.removeAttribute("aria-disabled");
      } else {
        copy.setAttribute("aria-disabled", "true");
      }
    });
  }

  document.querySelectorAll('.code-tabs [role="tablist"]').forEach(function (list) {
    list.hidden = false;
    var tabs = Array.prototype.slice.call(list.querySelectorAll('[role="tab"]'));
    tabs.forEach(function (tab, i) {
      tab.addEventListener("click", function () {
        var stack = tab.getAttribute("data-stack");
        selectStack(stack);
        rememberStack(stack);
      });
      tab.addEventListener("keydown", function (event) {
        var next;
        if (event.key === "ArrowRight") next = (i + 1) % tabs.length;
        else if (event.key === "ArrowLeft") next = (i + tabs.length - 1) % tabs.length;
        else if (event.key === "Home") next = 0;
        else if (event.key === "End") next = tabs.length - 1;
        else return;
        event.preventDefault();
        var stack = tabs[next].getAttribute("data-stack");
        selectStack(stack);
        rememberStack(stack);
        tabs[next].focus();
      });
    });
  });
  selectStack(storedStack());

  // CodeBlock and CodeTabs copy buttons. The snippet is read back out of the
  // rendered <code> (of the active panel, for CodeTabs), not held in a data
  // attribute, so there is only ever one copy of the text and the two cannot
  // drift.
  document.querySelectorAll(".code-block-copy").forEach(function (btn) {
    btn.addEventListener("click", function () {
      if (btn.getAttribute("aria-disabled") === "true") return;
      var block = btn.closest(".code-block");
      var code = block && (block.querySelector('[role="tabpanel"]:not([hidden]) code') || block.querySelector("code"));
      if (!code || !navigator.clipboard || !navigator.clipboard.writeText) return;
      navigator.clipboard.writeText(code.textContent).then(function () {
        btn.classList.add("copied");
        btn.textContent = "Copied";
        setTimeout(function () {
          btn.classList.remove("copied");
          btn.textContent = "Copy";
        }, 1200);
      }).catch(function () {});
    });
  });

  // Application primitives (#1462, #1463): one delegated listener per event type
  // on document, resolving event.target.closest('[data-...]'), the same pattern
  // a Yew SPA host uses. Glue only reflects state; it never fetches or sorts
  // data.
  var FOCUSABLE = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';
  var openers = {};

  function focusables(root) {
    return Array.prototype.filter.call(root.querySelectorAll(FOCUSABLE), function (el) {
      return !el.closest("[hidden]");
    });
  }

  function setExpanded(attr, id, value) {
    document.querySelectorAll("[" + attr + '="' + id + '"]').forEach(function (el) {
      el.setAttribute("aria-expanded", String(value));
    });
  }

  function popoverTrigger(p) {
    var bubble = p.querySelector(".eona-popover__bubble");
    return bubble && p.querySelector('[data-popover-toggle="' + bubble.id + '"]');
  }

  function closePopover(p, focusTrigger) {
    var bubble = p && p.querySelector(".eona-popover__bubble");
    if (!bubble) return;
    bubble.hidden = true;
    setExpanded("data-popover-toggle", bubble.id, false);
    var trigger = popoverTrigger(p);
    if (focusTrigger && trigger) trigger.focus();
  }

  function openPopovers() {
    return Array.prototype.filter.call(document.querySelectorAll(".eona-popover"), function (p) {
      var bubble = p.querySelector(".eona-popover__bubble");
      return bubble && !bubble.hidden;
    });
  }

  function closeDrawer(d, focusToggle) {
    if (!d) return;
    d.hidden = true;
    setExpanded("data-drawer-toggle", d.id, false);
    if (focusToggle) {
      var t = document.querySelector('[data-drawer-toggle="' + d.id + '"]');
      if (t) t.focus();
    }
  }

  function closeModal(m) {
    if (!m) return;
    m.hidden = true;
    var opener = openers[m.id];
    if (opener && opener.isConnected) opener.focus();
    delete openers[m.id];
  }

  function openModals() {
    return document.querySelectorAll(".eona-modal:not([hidden])");
  }

  function selectAppTab(tab) {
    var tabs = tab.closest(".eona-tabs");
    var name = tab.getAttribute("data-tab");
    tabs.querySelectorAll('[role="tab"]').forEach(function (t) {
      var on = t === tab;
      t.setAttribute("aria-selected", String(on));
      t.setAttribute("tabindex", on ? "0" : "-1");
    });
    Array.prototype.forEach.call(tabs.children, function (panel) {
      if (panel.getAttribute("role") === "tabpanel" && panel.hasAttribute("data-tab")) {
        panel.hidden = panel.getAttribute("data-tab") !== name;
      }
    });
  }

  function movePage(btn) {
    var nav = btn.closest(".eona-pagination");
    var pages = Array.prototype.slice.call(nav.querySelectorAll("li:not(.eona-pagination__edge) [data-page]"));
    var prev = nav.querySelector(".eona-pagination__link--prev");
    var next = nav.querySelector(".eona-pagination__link--next");
    var i = -1;
    pages.forEach(function (b, n) {
      if (b.getAttribute("aria-current") === "page") i = n;
    });
    var target = btn === prev ? i - 1 : btn === next ? i + 1 : pages.indexOf(btn);
    target = Math.max(0, Math.min(pages.length - 1, target));
    pages.forEach(function (b, n) {
      if (n === target) b.setAttribute("aria-current", "page");
      else b.removeAttribute("aria-current");
    });
    if (prev) prev.disabled = target === 0;
    if (next) next.disabled = target === pages.length - 1;
  }

  function onClick(event) {
    var target = event.target;
    var el;
    if ((el = target.closest("[data-copy]"))) {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(el.getAttribute("data-copy")).then(function () {
          el.setAttribute("data-copied", "");
          setTimeout(function () {
            el.removeAttribute("data-copied");
          }, 1500);
        }).catch(function () {});
      }
    } else if ((el = target.closest('.eona-tabs [role="tab"][data-tab]')) && !el.disabled) {
      selectAppTab(el);
    } else if ((el = target.closest("[data-dismiss]"))) {
      var what = el.getAttribute("data-dismiss");
      if (what === "alert") {
        var box = el.closest(".eona-toast") || el.closest(".eona-alert");
        if (box) box.remove();
      } else if (what === "popover") closePopover(el.closest(".eona-popover"), true);
      else if (what === "drawer") closeDrawer(el.closest(".eona-drawer"), true);
      else if (what === "modal") closeModal(el.closest(".eona-modal"));
    } else if ((el = target.closest("[data-shell-toggle]"))) {
      var shell = el.closest(".eona-shell");
      if (shell) {
        var state = shell.getAttribute("data-sidebar");
        var visible = state === "expanded" ||
          (state === "auto" && !!window.matchMedia && window.matchMedia("(min-width: 1024px)").matches);
        shell.setAttribute("data-sidebar", visible ? "collapsed" : "expanded");
        setExpanded("data-shell-toggle", el.getAttribute("data-shell-toggle"), !visible);
      }
    } else if ((el = target.closest("[data-sort]"))) {
      var th = el.closest("th");
      if (th) {
        var dir = th.getAttribute("aria-sort") === "ascending" ? "descending" : "ascending";
        th.parentNode.querySelectorAll("th[aria-sort]").forEach(function (other) {
          if (other !== th) other.setAttribute("aria-sort", "none");
        });
        th.setAttribute("aria-sort", dir);
      }
    } else if ((el = target.closest(".eona-pagination [data-page]")) && !el.disabled) {
      movePage(el);
    } else if ((el = target.closest("[data-clear]"))) {
      var input = document.getElementById(el.getAttribute("data-clear"));
      if (input) {
        input.value = "";
        input.dispatchEvent(new Event("input", { bubbles: true }));
        input.focus();
      }
    } else if ((el = target.closest("[data-popover-toggle]"))) {
      var pid = el.getAttribute("data-popover-toggle");
      var bubble = document.getElementById(pid);
      if (bubble) {
        if (bubble.hidden) {
          openPopovers().forEach(function (p) {
            if (!p.contains(bubble)) closePopover(p, false);
          });
          bubble.hidden = false;
          setExpanded("data-popover-toggle", pid, true);
        } else {
          closePopover(bubble.closest(".eona-popover"), false);
        }
      }
    } else if ((el = target.closest("[data-drawer-toggle]"))) {
      var did = el.getAttribute("data-drawer-toggle");
      var drawer = document.getElementById(did);
      if (drawer) {
        drawer.hidden = !drawer.hidden;
        var open = !drawer.hidden;
        setExpanded("data-drawer-toggle", did, open);
        if (open && !drawer.classList.contains("eona-drawer--inline")) {
          var close = drawer.querySelector(".eona-drawer__close");
          if (close) close.focus();
        }
      }
    } else if ((el = target.closest("[data-modal-open]"))) {
      var mid = el.getAttribute("data-modal-open");
      var modal = document.getElementById(mid);
      if (modal) {
        openers[mid] = el;
        modal.hidden = false;
        var dialog = modal.querySelector(".eona-modal__dialog");
        var first = dialog && focusables(dialog)[0];
        if (first) first.focus();
        else if (dialog) dialog.focus();
      }
    } else if ((el = target.closest(".eona-action-menu [data-action]"))) {
      var menu = el.closest("details.eona-action-menu");
      if (menu) menu.open = false;
    } else if (target.classList && target.classList.contains("eona-modal")) {
      closeModal(target);
    }

    openPopovers().forEach(function (p) {
      if (!p.contains(target)) closePopover(p, false);
    });
    document.querySelectorAll("details.eona-action-menu[open]").forEach(function (m) {
      if (!m.contains(target)) m.open = false;
    });
  }

  // Escape closes one layer: the menu or popover holding focus, else a visible
  // tooltip, else the overlay drawer holding focus, else (focus elsewhere) the
  // open popovers and menus.
  function escapeInnermost() {
    var active = document.activeElement;
    var layers = openPopovers()
      .concat(Array.prototype.slice.call(document.querySelectorAll("details.eona-action-menu[open]")))
      .filter(function (l) {
        return l.contains(active);
      });
    var layer = layers.filter(function (l) {
      return !layers.some(function (o) {
        return o !== l && l.contains(o);
      });
    })[0];
    if (layer) {
      if (layer.matches("details")) {
        layer.open = false;
        var summary = layer.querySelector("summary");
        if (summary) summary.focus();
      } else {
        closePopover(layer, true);
      }
      return;
    }
    var tips = Array.prototype.filter.call(document.querySelectorAll(".eona-tooltip"), function (t) {
      return t.matches(":hover, :focus-within");
    });
    if (tips.length) {
      tips.forEach(function (t) {
        t.setAttribute("data-dismissed", "");
      });
      return;
    }
    var drawer = Array.prototype.filter.call(
      document.querySelectorAll(".eona-drawer:not(.eona-drawer--inline):not([hidden])"),
      function (d) {
        return d.contains(active);
      }
    )[0];
    if (drawer) {
      closeDrawer(drawer, true);
      return;
    }
    openPopovers().forEach(function (p) {
      closePopover(p, false);
    });
    document.querySelectorAll("details.eona-action-menu[open]").forEach(function (m) {
      m.open = false;
    });
  }

  function onKeydown(event) {
    var key = event.key;
    var modals = openModals();
    var modal = modals.length ? modals[modals.length - 1] : null;
    if (key === "Tab" && modal) {
      var dialog = modal.querySelector(".eona-modal__dialog");
      var items = dialog ? focusables(dialog) : [];
      if (!items.length) return;
      var first = items[0];
      var last = items[items.length - 1];
      var active = document.activeElement;
      if (event.shiftKey && (active === first || active === dialog)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && active === last) {
        event.preventDefault();
        first.focus();
      }
    } else if (key === "Escape") {
      if (modal) {
        closeModal(modal);
        return;
      }
      escapeInnermost();
    } else if (key === "ArrowLeft" || key === "ArrowRight" || key === "Home" || key === "End") {
      var tab = event.target.closest && event.target.closest('.eona-tabs [role="tab"]');
      if (!tab) return;
      var list = tab.closest('[role="tablist"]') || tab.parentNode;
      var tabs = Array.prototype.filter.call(list.querySelectorAll('[role="tab"]'), function (t) {
        return !t.disabled;
      });
      var i = tabs.indexOf(tab);
      if (i < 0) return;
      var n;
      if (key === "ArrowRight") n = (i + 1) % tabs.length;
      else if (key === "ArrowLeft") n = (i + tabs.length - 1) % tabs.length;
      else if (key === "Home") n = 0;
      else n = tabs.length - 1;
      event.preventDefault();
      selectAppTab(tabs[n]);
      tabs[n].focus();
    }
  }

  function restoreTooltip(event) {
    var t = event.target.closest && event.target.closest(".eona-tooltip");
    if (t && !(event.relatedTarget && t.contains(event.relatedTarget))) {
      t.removeAttribute("data-dismissed");
    }
  }

  document.addEventListener("click", onClick);
  document.addEventListener("keydown", onKeydown);
  document.addEventListener("mouseout", restoreTooltip);
  document.addEventListener("focusout", restoreTooltip);
})();
