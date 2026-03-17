/**
 * Rust SDK Generation Pipeline
 *
 * Generates a Rust SDK crate from the program IDL using Codama.
 */

import * as path from 'path';
import { Codama } from 'codama';
import { renderVisitor as renderRustVisitor } from '@codama/renderers-rust';
import { ProgramConfig } from '../config.js';
import { createCrateStructure, writeCargoToml, writeLibRs, CrateDirs } from './crate-setup.js';
import { postProcessGenerated } from './post-process.js';

export interface RustGenerationContext {
  /** Base directory for generate-sdks tool */
  toolDir: string;
  /** Directory where crates will be generated */
  cratesDir: string;
  /** Directory containing templates */
  templatesDir: string;
  /** Program public key from IDL */
  programPublicKey?: string;
}

/**
 * Generate the Rust SDK crate.
 */
export async function generateRustSdk(
  config: ProgramConfig,
  codama: Codama,
  ctx: RustGenerationContext,
): Promise<void> {
  console.log(`\nGenerating Rust SDK for ${config.name}...`);

  // Stage 1: Create crate structure
  console.log('  Stage 1: Creating crate structure...');
  const dirs = await createCrateStructure(ctx.cratesDir, config);

  // Stage 2: Write Cargo.toml
  console.log('  Stage 2: Writing Cargo.toml...');
  await writeCargoToml(
    dirs,
    config,
    path.join(ctx.templatesDir, 'rust', 'Cargo.toml.template'),
  );

  // Stage 3: Render generated code using Codama
  console.log('  Stage 3: Rendering generated code...');
  codama.accept(
    renderRustVisitor(dirs.generated, {
      linkOverrides: config.rustLinkOverrides,
      renderParentInstructions: true,
    }),
  );

  // Stage 4: Post-process generated code
  console.log('  Stage 4: Post-processing generated code...');
  await postProcessGenerated(dirs, ctx.programPublicKey);

  // Stage 5: Write lib.rs
  console.log('  Stage 5: Writing lib.rs...');
  const programPublicKey = ctx.programPublicKey || 'UNKNOWN';
  await writeLibRs(
    dirs,
    config,
    programPublicKey,
    path.join(ctx.templatesDir, 'rust', 'lib.rs.template'),
  );

  console.log(`  Done! Crate generated at: ${dirs.root}`);
}
