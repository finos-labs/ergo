const deep = () =>
  new Proxy(function () {}, {
    get: (_t, key) => (key === "then" ? undefined : key === Symbol.toPrimitive ? () => 0 : deep()),
    apply: () => deep(),
    construct: () => deep(),
  });

const orElseDeep = (target) =>
  new Proxy(target, { get: (t, key) => (key in t ? t[key] : key === "then" ? undefined : deep()) });

const shown = { errors: [], texts: [], tooltips: [] };
const settings = { path: undefined, handlers: [] };
const channel = new Proxy({}, { get: (_t, key) => (key === "then" ? undefined : () => ({ dispose() {} })) });
const item = { show() {}, set text(value) { shown.texts.push(value); }, set tooltip(value) { shown.tooltips.push(value); } };

const stub = new Proxy(
  {
    workspace: orElseDeep({
      getConfiguration: () => ({ get: () => settings.path }),
      onDidChangeConfiguration: (handler) => {
        settings.handlers.push(handler);
        return { dispose() {} };
      },
    }),
    window: orElseDeep({
      createOutputChannel: () => channel,
      createStatusBarItem: () => item,
      showErrorMessage: (text) => {
        shown.errors.push(text);
        return Promise.resolve(undefined);
      },
    }),
    version: "1.91.0",
    StatusBarAlignment: { Right: 2 },
  },
  { get: (target, key) => (key in target ? target[key] : key === "then" ? undefined : deep()) },
);

module.exports = Object.assign(stub, { shown, settings });
