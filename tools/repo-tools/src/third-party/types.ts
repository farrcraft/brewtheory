/** The license list of the About screen. The UI imports these types, so this file uses nothing from Node. */
export interface ThirdParty {
  packages: ThirdPartyPackage[];
  /** Every license text once, because many packages share one. */
  texts: string[];
}

export interface ThirdPartyPackage {
  name: string;
  /** Missing for what has no version of its own. */
  version?: string;
  /** As the package states it, usually an SPDX expression. */
  license: string;
  /** Where its source code is. */
  source: string;
  /** Indexes into `ThirdParty.texts`. */
  texts: number[];
}
