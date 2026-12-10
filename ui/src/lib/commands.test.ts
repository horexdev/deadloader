import { describe, expect, it } from 'vitest';
import startupRs from '../../../crates/app/src/startup.rs?raw';
import apiTs from './api.ts?raw';

// `api.ts` is written by hand: nothing else ties its command names and arguments to the Rust side.
const commandSources = import.meta.glob<string>('../../../crates/app/src/commands/*.rs', {
  query: '?raw',
  import: 'default',
  eager: true,
});

/** Arguments Tauri fills in itself (managed state, the window, the app handle); the UI never sends them. */
const INJECTED = /<'_|\bWindow\b|\bWebviewWindow\b|\bAppHandle\b/;

function camel(name: string): string {
  return name.replace(/_([a-z0-9])/g, (_, c: string) => c.toUpperCase());
}

/** Splits at commas that are not inside brackets. */
function splitTopLevel(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let current = '';
  for (const ch of text) {
    if ('([{<'.includes(ch)) {
      depth += 1;
    } else if (')]}>'.includes(ch)) {
      depth -= 1;
    }
    if (ch === ',' && depth === 0) {
      parts.push(current);
      current = '';
    } else {
      current += ch;
    }
  }
  parts.push(current);
  return parts.map((p) => p.trim()).filter((p) => p !== '');
}

/** The text between the bracket at `open` and its partner. */
function bracketed(text: string, open: number): string {
  const pairs: Record<string, string> = { '(': ')', '{': '}', '[': ']' };
  const close = pairs[text[open] ?? ''];
  let depth = 0;
  for (let i = open; i < text.length; i += 1) {
    if (text[i] === text[open]) {
      depth += 1;
    } else if (text[i] === close) {
      depth -= 1;
      if (depth === 0) {
        return text.slice(open + 1, i);
      }
    }
  }
  throw new Error('unbalanced brackets');
}

/** `commands::<file>::<name>` inside `generate_handler![…]`. */
function registered(): string[] {
  const start = startupRs.indexOf('generate_handler![');
  const list = bracketed(startupRs, start + 'generate_handler!'.length);
  return [...list.matchAll(/commands::\w+::(\w+)/g)].map((m) => m[1] ?? '');
}

/** Every `#[tauri::command]` function with the arguments the UI has to send, in camelCase as Tauri expects them. */
function defined(): Map<string, string[]> {
  const found = new Map<string, string[]>();
  for (const source of Object.values(commandSources)) {
    for (const m of source.matchAll(/#\[tauri::command\]\s*pub (?:async )?fn (\w+)\s*(?:<[^>]*>)?\(/g)) {
      const open = (m.index ?? 0) + m[0].length - 1;
      const args = splitTopLevel(bracketed(source, open))
        .map((arg) => {
          const colon = arg.indexOf(':');
          const name = arg.slice(0, colon).replace(/^mut\s+/, '').trim();
          return { name, type: arg.slice(colon + 1).trim() };
        })
        .filter((arg) => !INJECTED.test(arg.type))
        .map((arg) => camel(arg.name));
      found.set(m[1] ?? '', args.sort());
    }
  }
  return found;
}

/** Every place `api.ts` invokes a command, with the keys of the argument object it sends there. */
function invoked(): { name: string; keys: string[] }[] {
  const found: { name: string; keys: string[] }[] = [];
  for (const m of apiTs.matchAll(/\b(?:call\w*|invoke)(?:<[^(]*>)?\(\s*'([a-z0-9_]+)'/g)) {
    const rest = apiTs.slice((m.index ?? 0) + m[0].length);
    const object = /^\s*,\s*\{/.exec(rest);
    const keys = object
      ? splitTopLevel(bracketed(rest, object[0].length - 1)).map((entry) => (/^[A-Za-z0-9_]+/.exec(entry) ?? [''])[0])
      : [];
    found.push({ name: m[1] ?? '', keys: keys.sort() });
  }
  return found;
}

describe('the commands of the core and their wrappers in api.ts', () => {
  it('finds the commands on both sides', () => {
    expect(registered().length).toBeGreaterThan(80);
    expect(invoked().length).toBeGreaterThan(80);
  });

  it('registers exactly the commands that are defined', () => {
    expect(registered().sort()).toEqual([...defined().keys()].sort());
  });

  it('has exactly one wrapper for every registered command and invokes nothing else', () => {
    expect(
      invoked()
        .map((call) => call.name)
        .sort(),
    ).toEqual(registered().sort());
  });

  it('sends each command the arguments it takes', () => {
    const rust = defined();
    const mismatched = invoked()
      .filter(({ name }) => rust.has(name))
      .filter(({ name, keys }) => JSON.stringify(keys) !== JSON.stringify(rust.get(name)))
      .map(({ name, keys }) => `${name}: api.ts sends {${keys.join(', ')}}, Rust takes {${(rust.get(name) ?? []).join(', ')}}`);
    expect(mismatched).toEqual([]);
  });

  it('lets the page name no file of its own choice: files come from the dialog or a drop, both in the core', () => {
    expect(registered()).not.toContain('import_paths');
  });
});
