// Node globals, but modules compiled for the client: Svelte runes run their effects only in the client build.
export default {
  name: "client",
  viteEnvironment: "client",
  setup: () => ({ teardown() {} }),
};
