// Blip's side of Play with a friend without a browser (web/blip_net.js on blip-net): the words a player sees, and no
// server. blip-net's own parts are tested in blip-net.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import { webcrypto } from 'node:crypto';
import { readdirSync } from 'node:fs';
import { blipNetSource } from './lib/blip-net.mjs';

const source = readFileSync(new URL('../web/blip_net.js', import.meta.url), 'utf8');
const context = { BLIP_GAMES: { rally: { name: 'RALLY', net: true }, serpent: { name: 'SERPENT' } }, TextEncoder, TextDecoder, crypto: webcrypto, setTimeout, clearTimeout, setInterval, clearInterval,
  URLSearchParams, Uint8Array, Promise, Math, JSON, Set, Date, Object, Array, Number, String, Error };
context.globalThis = context;
vm.runInNewContext(await blipNetSource(), context);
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
  for (const s of ['playing', 'connecting', 'slow', 'waiting', 'redialing', 'left', 'blocked', 'unheard', 'mismatch', 'busy', 'desync', 'moving']) {
    assert.ok(net.WORDS[s] && net.WORDS[s][0], s);
  }
  assert.deepEqual(Object.keys(net.ENDS).sort(), ['blocked', 'busy', 'desync', 'left', 'mismatch', 'unheard']);
});

test('every state of the beep has words, and they speak to the player, never of servers, codes or grown-ups', () => {
  for (const s of ['host-idle', 'guest-idle', 'guest-answer', 'checking', 'beeping', 'listening', 'heard', 'nomic', 'host-nomic', 'mic-blocked', 'mic-none', 'mic-unsafe', 'mic-browser', 'nonet', 'toolong']) {
    assert.ok(net.BEEP_WORDS[s] && net.BEEP_WORDS[s][0], s);
  }
  assert.match(net.BEEP_WORDS.beeping[0], /Sending the beep/);
  assert.match(net.BEEP_WORDS.listening[0], /Catching the beep/);
  assert.match(net.WORDS.playing[0], /^Linked!/);
  const all = JSON.stringify([net.WORDS, net.BEEP_WORDS]);
  assert.doesNotMatch(all, /server|broker|internet|meeting point|code|table|jack/i);
  assert.doesNotMatch(all, /adult|grown|parent|teacher|mom|dad/i);
});

test('every Wi-Fi trouble offers the Share Wi-Fi screen, and two networks are told apart from one that keeps devices apart', () => {
  for (const k of ['blocked', 'blocked-networks', 'unheard', 'slow', 'nonet', 'toolong']) {
    assert.ok(net.WIFI_HELP[k], k);
    assert.ok((net.WORDS[k] || net.BEEP_WORDS[k])[0], k);
  }
  assert.match(net.WORDS.blocked[0], /won't let devices talk/);
  assert.match(net.WORDS['blocked-networks'][0], /different Wi-Fi/);
  const page = readFileSync(new URL('../web/wifi.html', import.meta.url), 'utf8');
  assert.match(page, /Personal Hotspot/);
  assert.match(page, /Wi-Fi hotspot/);
  assert.doesNotMatch(page, /adult|grown|parent|teacher|server|code|table|jack/i);
  assert.match(readFileSync(new URL('../web/sw.js', import.meta.url), 'utf8'), /"\/blip\/wifi\.html"/, 'works offline');
});

test('no server anywhere: the web pages name no broker, STUN, TURN or socket', async () => {
  const dir = new URL('../web/', import.meta.url);
  // Ours, not the engine's vendored bundle (miniquad's mq_js_bundle.js carries an unused network plugin).
  const files = readdirSync(dir).filter((f) => /\.(js|html)$/.test(f) && !/^mq_js_bundle|\.min\.js$/.test(f));
  assert.ok(files.includes('blip_net.js') && files.includes('lobby.html'));
  for (const f of files) {
    const text = readFileSync(new URL(f, dir), 'utf8');
    const hit = text.match(/['"`](?:stun|turns?):|wss:\/\/|mqtt|new WebSocket|hivemq|emqx|mosquitto/i);
    assert.equal(hit && hit[0], null, f);
  }
  const netSource = readFileSync(new URL('blip_net.js', dir), 'utf8');
  assert.equal((netSource.match(/fetch\(/g) || []).length, 1, 'one fetch: the page\'s own wasm, for its build');
  // blip-net itself: no server either (its own tests check the same).
  const lib = await blipNetSource();
  assert.match(lib, /iceServers: \[\]/);
  assert.equal(lib.match(/['"`](?:stun|turns?):|wss?:\/\/|new WebSocket|fetch\(/i), null);
});
