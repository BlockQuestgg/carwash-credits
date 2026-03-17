/**
 * Rust Crate Setup
 *
 * Creates the directory structure and scaffold files for the SDK crate.
 */

import * as fs from 'fs/promises';
import * as path from 'path';
import { ProgramConfig } from '../config.js';

export interface CrateDirs {
  root: string;
  src: string;
  generated: string;
}

/**
 * Creates the crate directory structure.
 */
export async function createCrateStructure(
  cratesDir: string,
  config: ProgramConfig,
): Promise<CrateDirs> {
  const root = path.join(cratesDir, config.crateName);
  const src = path.join(root, 'src');
  const generated = path.join(src, 'generated');

  await fs.mkdir(generated, { recursive: true });

  return { root, src, generated };
}

/**
 * Writes the Cargo.toml file from template.
 */
export async function writeCargoToml(
  dirs: CrateDirs,
  config: ProgramConfig,
  templatePath: string,
): Promise<void> {
  const template = await fs.readFile(templatePath, 'utf-8');

  const content = template
    .replace(/\{\{CRATE_NAME\}\}/g, config.crateName)
    .replace(/\{\{DESCRIPTION\}\}/g, config.description);

  await fs.writeFile(path.join(dirs.root, 'Cargo.toml'), content);
}

/**
 * Writes the lib.rs file from template.
 */
export async function writeLibRs(
  dirs: CrateDirs,
  config: ProgramConfig,
  programId: string,
  templatePath: string,
): Promise<void> {
  const template = await fs.readFile(templatePath, 'utf-8');

  const content = template
    .replace(/\{\{DESCRIPTION\}\}/g, config.description)
    .replace(/\{\{PROGRAM_NAME\}\}/g, config.name)
    .replace(/\{\{PROGRAM_ID\}\}/g, programId)
    .replace(/\{\{PROGRAM_ID_CONST\}\}/g, config.programIdConst);

  await fs.writeFile(path.join(dirs.src, 'lib.rs'), content);
}
