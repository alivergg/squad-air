(function () {
  "use strict";

  var SUPPORTED_LANGS = ["en", "ru", "uk", "tr", "pt-BR"];
  var LANG_LABELS = { en: "EN", ru: "RU", uk: "UK", tr: "TR", "pt-BR": "PT" };
  var DEFAULT_LANG = "en";
  var STORAGE_KEY = "squadair_lang";
  var BASE_PATH = "assets/i18n/";
  var I18N_VERSION = "20261204";

  var cache = Object.create(null);
  var currentLang = DEFAULT_LANG;
  var activeRequestId = 0;

  function isSupported(lang) {
    return typeof lang === "string" && SUPPORTED_LANGS.indexOf(lang) !== -1;
  }

  function normalizeLangTag(tag) {
    if (!tag || typeof tag !== "string") return null;
    var lower = tag.trim().toLowerCase();
    if (!lower) return null;
    if (lower.indexOf("ru") === 0) return "ru";
    if (lower.indexOf("uk") === 0) return "uk";
    if (lower.indexOf("tr") === 0) return "tr";
    if (lower.indexOf("pt") === 0) return "pt-BR";
    if (lower.indexOf("en") === 0) return "en";
    return null;
  }

  function readQueryLang() {
    try {
      var params = new URLSearchParams(window.location.search);
      var raw = params.get("lang");
      var normalized = normalizeLangTag(raw);
      return normalized && isSupported(normalized) ? normalized : null;
    } catch (_err) {
      return null;
    }
  }

  function readStoredLang() {
    try {
      var stored = window.localStorage.getItem(STORAGE_KEY);
      return isSupported(stored) ? stored : null;
    } catch (_err) {
      return null;
    }
  }

  function writeStoredLang(lang) {
    try {
      window.localStorage.setItem(STORAGE_KEY, lang);
    } catch (_err) {
      // Ignore storage errors in restricted browsing contexts
    }
  }

  function detectBrowserLang() {
    var candidates = [];
    if (typeof navigator !== "undefined") {
      if (Array.isArray(navigator.languages) && navigator.languages.length > 0) {
        candidates = navigator.languages;
      } else if (navigator.language) {
        candidates = [navigator.language];
      }
    }

    for (var i = 0; i < candidates.length; i += 1) {
      var matched = normalizeLangTag(candidates[i]);
      if (matched && isSupported(matched)) {
        return matched;
      }
    }

    return DEFAULT_LANG;
  }

  function interpolate(template, vars) {
    if (typeof template !== "string" || !vars || typeof vars !== "object") {
      return template;
    }
    return template.replace(/\{([a-zA-Z0-9_]+)\}/g, function (match, key) {
      return Object.prototype.hasOwnProperty.call(vars, key) && vars[key] != null
        ? String(vars[key])
        : match;
    });
  }

  function t(key, varsOrFallback, maybeFallback) {
    var vars = null;
    var fallback = null;

    if (typeof varsOrFallback === "string") {
      fallback = varsOrFallback;
    } else if (varsOrFallback && typeof varsOrFallback === "object") {
      vars = varsOrFallback;
      if (typeof maybeFallback === "string") {
        fallback = maybeFallback;
      }
    }

    var activeDict = cache[currentLang];
    var defaultDict = cache[DEFAULT_LANG];
    var raw;

    if (activeDict && Object.prototype.hasOwnProperty.call(activeDict, key)) {
      raw = activeDict[key];
    } else if (defaultDict && Object.prototype.hasOwnProperty.call(defaultDict, key)) {
      raw = defaultDict[key];
    } else if (fallback !== null) {
      raw = fallback;
    } else {
      raw = key;
    }

    return interpolate(raw, vars);
  }

  function updateLangButtons(lang) {
    var buttons = document.querySelectorAll("[data-lang-btn]");
    for (var i = 0; i < buttons.length; i += 1) {
      var btn = buttons[i];
      var btnLang = btn.getAttribute("data-lang-btn");
      btn.setAttribute("aria-pressed", btnLang === lang ? "true" : "false");
    }
    var code = LANG_LABELS[lang] || "EN";
    var currentLabels = document.querySelectorAll("[data-lang-current]");
    for (var j = 0; j < currentLabels.length; j += 1) {
      currentLabels[j].textContent = code;
    }
  }

  function applyDictionary(lang, dict) {
    if (typeof document === "undefined") return;

    document.documentElement.lang = lang;
    updateLangButtons(lang);

    if (!dict || typeof dict !== "object") {
      return;
    }

    if (Object.prototype.hasOwnProperty.call(dict, "meta.title") && typeof dict["meta.title"] === "string") {
      document.title = dict["meta.title"];
    }

    var textNodes = document.querySelectorAll("[data-i18n]");
    for (var i = 0; i < textNodes.length; i += 1) {
      var el = textNodes[i];
      var key = el.getAttribute("data-i18n");
      if (key && Object.prototype.hasOwnProperty.call(dict, key)) {
        el.textContent = dict[key];
      }
    }

    var htmlNodes = document.querySelectorAll("[data-i18n-html]");
    for (var j = 0; j < htmlNodes.length; j += 1) {
      var htmlEl = htmlNodes[j];
      var htmlKey = htmlEl.getAttribute("data-i18n-html");
      if (htmlKey && Object.prototype.hasOwnProperty.call(dict, htmlKey)) {
        htmlEl.innerHTML = dict[htmlKey];
      }
    }

    var ariaNodes = document.querySelectorAll("[data-i18n-aria]");
    for (var k = 0; k < ariaNodes.length; k += 1) {
      var ariaEl = ariaNodes[k];
      var ariaKey = ariaEl.getAttribute("data-i18n-aria");
      if (ariaKey && Object.prototype.hasOwnProperty.call(dict, ariaKey)) {
        ariaEl.setAttribute("aria-label", dict[ariaKey]);
      }
    }

    var taglineNodes = document.querySelectorAll("[data-tagline-key]");
    for (var m = 0; m < taglineNodes.length; m += 1) {
      var tagEl = taglineNodes[m];
      var tagKey = tagEl.getAttribute("data-tagline-key");
      if (tagKey && Object.prototype.hasOwnProperty.call(dict, tagKey)) {
        tagEl.setAttribute("data-tagline-lines", dict[tagKey]);
      }
    }
  }

  function fetchDictionary(lang) {
    if (cache[lang]) {
      return Promise.resolve(cache[lang]);
    }

    var url = BASE_PATH + encodeURIComponent(lang) + ".json?v=" + I18N_VERSION;
    return fetch(url, { credentials: "same-origin" }).then(function (response) {
      if (!response.ok) {
        throw new Error("Failed to load i18n dictionary for " + lang + " (" + response.status + ")");
      }
      return response.json().then(function (data) {
        if (!data || typeof data !== "object") {
          throw new Error("Invalid i18n JSON payload for " + lang);
        }
        cache[lang] = data;
        return data;
      });
    });
  }

  function closeLangMenu() {
    var menu = document.getElementById("lang-menu");
    var trigger = document.getElementById("lang-trigger");
    if (!menu) return;
    if (Object.hasOwn(HTMLElement.prototype, "popover")) {
      if (menu.matches(":popover-open")) {
        menu.hidePopover();
      }
    } else {
      menu.classList.remove(":popover-open");
    }
    if (trigger) {
      trigger.setAttribute("aria-expanded", "false");
    }
  }

  function positionLangMenuFallback(trigger, menu) {
    if (typeof CSS !== "undefined" && CSS.supports && CSS.supports("position-area", "block-end")) {
      return;
    }
    var rect = trigger.getBoundingClientRect();
    var menuRect = menu.getBoundingClientRect();
    var margin = 12;
    var gap = 8;
    var top = rect.bottom + gap;
    if (top + menuRect.height > window.innerHeight - margin && rect.top - gap - menuRect.height >= margin) {
      top = rect.top - gap - menuRect.height;
    }
    var left = rect.right - menuRect.width;
    left = Math.max(margin, Math.min(left, window.innerWidth - menuRect.width - margin));
    menu.style.top = Math.round(top) + "px";
    menu.style.left = Math.round(left) + "px";
  }

  function initLangDropdown() {
    var menu = document.getElementById("lang-menu");
    var trigger = document.getElementById("lang-trigger");
    if (!menu || !trigger || menu.getAttribute("data-dropdown-bound") === "true") return;
    menu.setAttribute("data-dropdown-bound", "true");

    var supportsPopover = Object.hasOwn(HTMLElement.prototype, "popover");

    if (supportsPopover) {
      menu.addEventListener("toggle", function (event) {
        var isOpen = event.newState === "open";
        trigger.setAttribute("aria-expanded", isOpen ? "true" : "false");
        if (isOpen) {
          positionLangMenuFallback(trigger, menu);
        }
      });
    } else {
      trigger.addEventListener("click", function () {
        var opening = !menu.classList.contains(":popover-open");
        if (opening) {
          menu.classList.add(":popover-open");
          trigger.setAttribute("aria-expanded", "true");
          positionLangMenuFallback(trigger, menu);
        } else {
          closeLangMenu();
        }
      });

      document.addEventListener("keydown", function (event) {
        if (event.key === "Escape" && menu.classList.contains(":popover-open")) {
          closeLangMenu();
          trigger.focus();
        }
      });

      document.addEventListener("click", function (event) {
        if (menu.classList.contains(":popover-open") && !menu.contains(event.target) && !trigger.contains(event.target)) {
          closeLangMenu();
        }
      });
    }
  }

  function bindLangButtons() {
    if (typeof document === "undefined") return;
    var buttons = document.querySelectorAll("[data-lang-btn]");
    for (var i = 0; i < buttons.length; i += 1) {
      var btn = buttons[i];
      if (btn.getAttribute("data-i18n-bound") === "true") continue;
      btn.setAttribute("data-i18n-bound", "true");
      btn.addEventListener("click", function (event) {
        var target = event.currentTarget;
        var targetLang = target && target.dataset ? target.dataset.langBtn : null;
        if (targetLang) {
          setLang(targetLang);
        }
        if (target && target.closest && target.closest("#lang-menu")) {
          closeLangMenu();
        }
      });
    }
  }

  function dispatchLangChange(lang, dict) {
    if (typeof window === "undefined" || typeof window.dispatchEvent !== "function") return;
    var event;
    try {
      event = new CustomEvent("squadair:langchange", {
        detail: { lang: lang, dict: dict || {} }
      });
    } catch (_err) {
      event = document.createEvent("CustomEvent");
      event.initCustomEvent("squadair:langchange", false, false, {
        lang: lang,
        dict: dict || {}
      });
    }
    window.dispatchEvent(event);
  }

  function setLang(lang) {
    var targetLang = isSupported(lang) ? lang : DEFAULT_LANG;
    var reqId = ++activeRequestId;

    writeStoredLang(targetLang);

    return fetchDictionary(targetLang)
      .then(function (dict) {
        if (reqId !== activeRequestId) {
          return { lang: currentLang, dict: cache[currentLang] || {} };
        }
        currentLang = targetLang;
        applyDictionary(targetLang, dict);
        dispatchLangChange(targetLang, dict);
        return { lang: targetLang, dict: dict };
      })
      .catch(function () {
        if (reqId !== activeRequestId) {
          return { lang: currentLang, dict: cache[currentLang] || {} };
        }
        if (targetLang === DEFAULT_LANG || !cache[currentLang]) {
          currentLang = DEFAULT_LANG;
        }
        document.documentElement.lang = currentLang;
        updateLangButtons(currentLang);
        dispatchLangChange(currentLang, cache[currentLang] || {});
        return { lang: currentLang, dict: cache[currentLang] || {} };
      });
  }

  function getLang() {
    return currentLang;
  }

  function init() {
    bindLangButtons();
    initLangDropdown();
    var initialLang = readQueryLang() || readStoredLang() || detectBrowserLang();
    return setLang(initialLang);
  }

  var readyPromise;
  if (typeof document !== "undefined" && document.readyState === "loading") {
    readyPromise = new Promise(function (resolve) {
      document.addEventListener(
        "DOMContentLoaded",
        function () {
          init().then(resolve);
        },
        { once: true }
      );
    });
  } else {
    readyPromise = init();
  }

  window.SquadAirI18n = {
    t: t,
    setLang: setLang,
    getLang: getLang,
    ready: readyPromise
  };
})();
