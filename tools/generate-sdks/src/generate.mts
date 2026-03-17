#!/usr/bin/env tsx
/**
 * SDK Generation Entry Point
 *
 * Generates a Rust SDK crate from the Car Wash program IDL.
 *
 * Usage:
 *   tsx src/generate.mts
 */

import * as fs from 'fs/promises';
import * as path from 'path';
import { fileURLToPath } from 'url';
import { createFromRoot, rootNode, ProgramNode } from 'codama';
import { getProgramConfig } from './config.js';
import { generateRustSdk, RustGenerationContext } from './rust/index.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

/** Tool root directory */
const TOOL_DIR = path.resolve(__dirname, '..');

/** Workspace root directory */
const WORKSPACE_DIR = path.resolve(TOOL_DIR, '../..');

/** Generated crates directory */
const CRATES_DIR = path.join(WORKSPACE_DIR, 'crates/generated');

/** Templates directory */
const TEMPLATES_DIR = path.join(TOOL_DIR, 'templates');

/**
 * Main entry point.
 */
async function main(): Promise<void> {
  console.log('Car Wash SDK Generator\n');
  console.log('==============================');

  const config = getProgramConfig();

  // Load IDL (already in Codama format from star_frame)
  const idlPath = path.join(TOOL_DIR, config.idlPath);
  console.log(`\nLoading IDL from ${config.idlPath}...`);
  const content = await fs.readFile(idlPath, 'utf-8');
  const idl = JSON.parse(content);

  // Create Codama instance from Codama-format IDL
  const codama = createFromRoot(rootNode(idl as ProgramNode));
  const publicKey: string = idl.publicKey || '';

  // Apply visitor transformations
  console.log('Applying AST transformations...');
  config.visitor(codama);

  // Ensure crates directory exists
  await fs.mkdir(CRATES_DIR, { recursive: true });

  const ctx: RustGenerationContext = {
    toolDir: TOOL_DIR,
    cratesDir: CRATES_DIR,
    templatesDir: TEMPLATES_DIR,
    programPublicKey: publicKey,
  };

  // Generate Rust SDK
  await generateRustSdk(config, codama, ctx);

  console.log('\n==============================');
  console.log('SDK generation complete!');
  console.log(`\nGenerated crate in: ${path.join(CRATES_DIR, config.crateName)}`);
}

main().catch((error) => {
  console.error('Error:', error);
  process.exit(1);
});
