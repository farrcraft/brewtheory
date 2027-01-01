// A relative import isn't allowed inside `declare module`.
type ThirdPartyList = import("../../../../../tools/repo-tools/src/third-party/types.ts").ThirdParty;

/** Made by the plugin in vite.config.ts when the UI is built. */
declare module "virtual:third-party" {
  const list: ThirdPartyList;
  export default list;
}
