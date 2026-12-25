// Shared Epsilon language preference: URL prefix, signed-in account, this browser, browser languages, English.
(() => {
  const LANGUAGES = ['en', 'nl', 'de'];
  const ACCOUNT = 'https://epsilonkit.id/api/me/preferences';
  const NAME = 'eps_lang';
  // Marks a choice made in this tab. It lives in sessionStorage.
  const JUST_CHOSEN = 'eps_lang_chosen';

  // Accept only supported languages, because cookies and responses can hold anything.
  const known = (value) => (LANGUAGES.includes(value) ? value : null);

  function attempt(action) {
    try {
      return action();
    } catch {
      return null; // Storage can be blocked. The page still works without it.
    }
  }

  // The choice kept in this browser. The cookie comes before localStorage.
  function stored() {
    const cookie = document.cookie.match(/(?:^|; )eps_lang=([^;]*)/)?.[1];
    return known(cookie) ?? known(attempt(() => localStorage.getItem(NAME)));
  }

  // Keep a choice for a year.
  function store(language) {
    const secure = location.protocol === 'https:' ? '; Secure' : '';
    document.cookie = `${NAME}=${language}; Path=/; Max-Age=31536000; SameSite=Lax${secure}`;
    attempt(() => localStorage.setItem(NAME, language));
  }

  // Signed-out visitors get a 401. A failure of any kind leaves the local choice in place.
  async function account(options) {
    try {
      const response = await fetch(ACCOUNT, {
        credentials: 'include',
        signal: AbortSignal.timeout(2000),
        ...options,
      });
      return response.ok ? known((await response.json()).language) : null;
    } catch {
      return null;
    }
  }

  // The first supported language in the browser's order of preference, without its region.
  function browserLanguage() {
    for (const tag of navigator.languages) {
      const language = known(tag.toLowerCase().split('-')[0]);
      if (language) return language;
    }
    return 'en';
  }

  // Pick the language for a visit to the bare homepage.
  async function resolve() {
    const local = stored();
    if (!local) return browserLanguage();
    // A click on the selector wins over an account value that may not be saved yet.
    if (attempt(() => sessionStorage.getItem(JUST_CHOSEN))) return local;
    const saved = await account();
    // The visitor may have used the selector while the account was loading.
    if (attempt(() => sessionStorage.getItem(JUST_CHOSEN))) return stored() ?? local;
    if (saved) store(saved);
    return saved ?? local;
  }

  // Save an explicit choice here and in the account. keepalive lets the request finish while the
  // browser moves to the next page.
  function choose(/** @type {string} */ language) {
    store(language);
    attempt(() => sessionStorage.setItem(JUST_CHOSEN, '1'));
    void account({
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ language }),
      keepalive: true,
    });
  }

  document.querySelectorAll('.languages a').forEach((/** @type {HTMLAnchorElement} */ link) => {
    // Mark the English link, so / knows it was chosen however the link is opened.
    if (link.hreflang === 'en') link.search = '?lang=en';
    link.addEventListener('click', () => {
      if (link.hreflang !== 'en') choose(link.hreflang);
      link.hash = location.hash;
    });
  });

  // Only the bare homepage redirects. /nl/ and /de/ are explicit choices.
  if (location.pathname === '/') {
    const url = new URL(location.href);
    if (url.searchParams.get('lang') === 'en') {
      choose('en');
      url.searchParams.delete('lang');
      history.replaceState(null, '', url);
    }
    void resolve().then((language) => {
      if (language !== 'en') location.replace(`/${language}/${location.search}${location.hash}`);
    });
  }
})();
