// The API reference page. It builds one section with a request form for each operation in
// /openapi.json, so the page cannot differ from the contract.

// The key lives only in this variable. Do not put it in storage, URLs, examples or logs.
let key = '';

const get = (id) => document.getElementById(id);

// Advice for the statuses that a reader can act on.
const HELP = {
  401: 'This server needs a valid API key. Set one under Authorize and send again.',
  402: 'Payment is required for this request. Check the billing for this key.',
  403: 'This key is not allowed to make this request. Use a different key.',
  429: 'Too many requests. Wait before you send again.',
};

// Create an element. The text is set as text, never as HTML.
function make(tag, text = '', props = {}) {
  return Object.assign(document.createElement(tag), { textContent: text }, props);
}

// Keep the key, or forget it when the value is empty, and clear the input field.
function setKey(value) {
  key = value;
  get('key').value = '';
  get('clear').disabled = !key;
  get('authorize').querySelector('button').textContent = key ? 'Change key' : 'Use key';
  get('key-status').textContent = key ? 'Key set for this tab.' : 'No key set.';
}

// Build a request body from the defaults and examples in the contract.
function example(schema, contract) {
  const model = contract.components.schemas[schema.$ref.split('/').pop()];
  const body = {};
  for (const [name, field] of Object.entries(model.properties)) {
    body[name] = field.default ?? field.examples?.[0] ?? '';
  }
  return JSON.stringify(body, null, 2);
}

// Write the same request as a shell command. The key stays a variable name.
function curl(method, path, body, secured) {
  const lines = [`curl -f ${location.origin}${path}`];
  if (secured) lines.push(`-H "Authorization: Bearer $RAYKIT_API_KEY"`);
  if (body)
    lines.push(
      `-H 'Content-Type: application/json'`,
      `-d '${JSON.stringify(JSON.parse(body))}'`,
      '-o render.jpg',
    );
  return lines.join(' \\\n  ');
}

// Send a request and show the status, any advice, and the image or text of the response.
async function send(method, path, body, secured, output) {
  const status = make('p', 'Sending…');
  output.replaceChildren(status);
  const headers = {};
  if (body) headers['Content-Type'] = 'application/json';
  if (secured && key) headers.Authorization = `Bearer ${key}`;
  let response;
  try {
    response = await fetch(path, { method, headers, body, credentials: 'omit', cache: 'no-store' });
  } catch {
    status.textContent = 'No response. Check that raykit-api is still running.';
    return;
  }
  status.textContent = `${response.status} ${response.statusText}`.trim();
  if (HELP[response.status]) {
    const wait = Number(response.headers.get('Retry-After'));
    const hint = response.status === 429 && wait ? ` The server asks for ${wait} seconds.` : '';
    output.append(make('p', HELP[response.status] + hint));
  }
  if (response.headers.get('Content-Type')?.startsWith('image/')) {
    const image = make('img', '', { alt: 'Rendered preview' });
    image.src = URL.createObjectURL(await response.blob());
    // Free the image data once the browser has decoded it.
    image.onload = () => URL.revokeObjectURL(image.src);
    output.append(image);
  } else {
    output.append(make('pre', await response.text()));
  }
}

// Build the section for one operation: description, command, form and output.
function operation(method, path, details, contract) {
  const section = make('section');
  const title = make('h2', '', { id: details.operationId });
  title.append(make('span', method, { className: 'method' }), ` ${path}`);
  section.setAttribute('aria-labelledby', title.id);
  section.append(title, make('p', details.description ?? details.summary));
  const secured = Boolean(details.security);
  const schema = details.requestBody?.content['application/json'].schema;
  const body = schema && example(schema, contract);
  section.append(make('pre', curl(method, path, body, secured)));
  const form = make('form');
  let input;
  if (body) {
    input = make('textarea', body, { id: `${title.id}-body`, rows: 6, spellcheck: false });
    form.append(make('label', 'JSON body', { htmlFor: input.id }), input);
  }
  form.append(make('button', 'Send request'));
  const output = make('div');
  output.setAttribute('role', 'status');
  form.onsubmit = async (event) => {
    event.preventDefault();
    const button = form.querySelector('button');
    button.disabled = true;
    try {
      await send(method, path, input?.value, secured, output);
    } catch {
      output.append(make('p', 'The response ended early. Send the request again.'));
    } finally {
      button.disabled = false;
    }
  };
  section.append(form, output);
  return section;
}

get('authorize').onsubmit = (event) => {
  event.preventDefault();
  setKey(get('key').value.trim());
};
get('clear').onclick = () => {
  setKey('');
  get('key').focus();
};

try {
  const contract = await (await fetch('/openapi.json')).json();
  get('version').textContent = contract.info.version;
  for (const [path, methods] of Object.entries(contract.paths)) {
    for (const [method, details] of Object.entries(methods)) {
      get('operations').append(operation(method.toUpperCase(), path, details, contract));
    }
  }
} catch {
  get('operations').append(
    make('p', 'The API contract did not load. Reload the page to try again.'),
  );
}
