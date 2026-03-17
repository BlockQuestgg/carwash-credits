/**
 * SDK Generation Configuration
 *
 * Defines the program configuration for generating the Rust SDK crate.
 */

import { Codama } from 'codama';

export interface ProgramConfig {
  /** Display name */
  name: string;
  /** Path to IDL file (relative to generate-sdks directory) */
  idlPath: string;
  /** Rust crate name */
  crateName: string;
  /** Crate description */
  description: string;
  /** Program ID constant name */
  programIdConst: string;
  /** Visitor function to apply AST transformations */
  visitor: (codama: Codama) => void;
  /** Link overrides for Rust renderer */
  rustLinkOverrides: Record<string, Record<string, string>>;
}

/**
 * Car Wash program configuration.
 */
const PROGRAM_CONFIG: ProgramConfig = {
  name: 'Car Wash',
  idlPath: '../../program/idl.json',
  crateName: 'carwash-sdk',
  description: 'Rust SDK for the Car Wash Credits program',
  programIdConst: 'CARWASH_ID',
  visitor: (_codama: Codama) => {
    // No-op — IDL names are already correct from star_frame
  },
  rustLinkOverrides: {},
};

/**
 * Get the program configuration.
 */
export function getProgramConfig(): ProgramConfig {
  return PROGRAM_CONFIG;
}
