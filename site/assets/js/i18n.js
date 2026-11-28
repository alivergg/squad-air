(function () {
  "use strict";

  var SUPPORTED_LANGS = ["en", "ru", "uk", "tr", "pt-BR"];
  var DEFAULT_LANG = "en";
  var STORAGE_KEY = "squadair_lang";
  var BASE_PATH = "assets/i18n/";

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

    var url = BASE_PATH + encodeURIComponent(lang) + ".json";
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
    var initialLang = readStoredLang() || detectBrowserLang();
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
