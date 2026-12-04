// The pure parts of web/blip_net.js without a browser: table codes, seeds, the words a player sees, and no server.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import { webcrypto } from 'node:crypto';
import { readdirSync } from 'node:fs';

const source = readFileSync(new URL('../web/blip_net.js', import.meta.url), 'utf8');
const context = { BLIP_GAMES: { rally: { name: 'RALLY', net: true }, serpent: { name: 'SERPENT' } }, TextEncoder, TextDecoder, crypto: webcrypto, setTimeout, clearTimeout, setInterval, clearInterval,
  URLSearchParams, Uint8Array, Promise, Math, JSON, Set, Date, Object, Array, Number, String, Error };
context.globalThis = context;
vm.runInNewContext(source, context);
const net = context.BlipNet;

test('table codes use only letters that cannot be misread', () => {
  const seen = new Set();
  for (let i = 0; i < 2000; i++) {
    const code = net.tableCode();
    assert.match(code, /^[ACDEFHJKLMNPRTWXY]{4}$/);
    assert.ok(net.validCode(code));
    seen.add(code);
  }
  assert.ok(seen.size > 1900, 'codes repeat too often');
  // A random number of 1 (out of range) still gives a letter.
  assert.ok(net.validCode(net.tableCode(() => 0.9999999999)));
  for (const bad of ['', 'ABCD', 'acde', 'ACDEF', 'AC0E', null, 7, 'ACD ']) assert.equal(net.validCode(bad), false, String(bad));
});

test('both devices derive the same seed from the code, and codes differ', () => {
  assert.equal(net.seedFor('ACDE'), net.seedFor('ACDE'));
  assert.notEqual(net.seedFor('ACDE'), net.seedFor('ACDF'));
  assert.ok(Number.isInteger(net.seedFor('YYYY')) && net.seedFor('YYYY') >= 0 && net.seedFor('YYYY') < 2 ** 32);
});

test('every status a player can see has words, and the ends are the ones that leave', () => {
  // While looking the card speaks for the beep itself (BEEP_WORDS).
  for (const s of ['playing', 'connecting', 'slow', 'waiting', 'redialing', 'left', 'blocked', 'unheard', 'mismatch', 'busy', 'desync']) {
    assert.ok(net.WORDS[s] && net.WORDS[s][0], s);
  }
  assert.deepEqual(Object.keys(net.ENDS).sort(), ['blocked', 'busy', 'desync', 'left', 'mismatch', 'unheard']);
});

test('every state of the beep has words, and they speak of jacking in, never of servers or codes', () => {
  for (const s of ['host-idle', 'guest-idle', 'guest-answer', 'checking', 'beeping', 'listening', 'heard', 'nomic', 'nonet', 'toolong']) {
    assert.ok(net.BEEP_WORDS[s] && net.BEEP_WORDS[s][0], s);
  }
  assert.match(net.BEEP_WORDS.beeping[0] + net.BEEP_WORDS.listening[0], /JACKING IN/);
  assert.equal(net.WORDS.playing[0], 'JACKED IN');
  const all = JSON.stringify([net.WORDS, net.BEEP_WORDS]);
  assert.doesNotMatch(all, /SERVER|BROKER|INTERNET|MEETING POINT|CODE|TABLE/);
});

test('no server anywhere: the web pages name no broker, STUN, TURN or socket', () => {
  const dir = new URL('../web/', import.meta.url);
  // Ours, not the engine's vendored bundle (miniquad's mq_js_bundle.js carries an unused network plugin).
  const files = readdirSync(dir).filter((f) => /\.(js|html)$/.test(f) && !/^mq_js_bundle|\.min\.js$/.test(f));
  assert.ok(files.includes('blip_net.js') && files.includes('blip_beep.js') && files.includes('lobby.html'));
  for (const f of files) {
    const text = readFileSync(new URL(f, dir), 'utf8');
    const hit = text.match(/['"`](?:stun|turns?):|wss:\/\/|mqtt|new WebSocket|hivemq|emqx|mosquitto/i);
    assert.equal(hit && hit[0], null, f);
  }
  const netSource = readFileSync(new URL('blip_net.js', dir), 'utf8');
  assert.match(netSource, /iceServers: \[\]/);
  assert.equal((netSource.match(/fetch\(/g) || []).length, 1, 'one fetch: the page\'s own wasm, for its build');
});
