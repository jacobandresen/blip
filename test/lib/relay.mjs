// A relay of our own for the lobby's codes, in place of the public ones: a WebSocket server that passes each message on to
// the others in its room.

import { createServer } from 'node:http';
import { createHash } from 'node:crypto';

export function startLocalRelay() {
  const rooms = new Map(), sockets = new Set();
  const sendFrame = (sock, text) => {
    const data = Buffer.from(text, 'utf8');
    const hdr = data.length < 126 ? Buffer.from([0x81, data.length]) : Buffer.from([0x81, 126, data.length >> 8, data.length & 255]);
    try { sock.write(Buffer.concat([hdr, data])); } catch {}
  };
  const server = createServer();
  server.on('upgrade', (req, sock) => {
    const accept = createHash('sha1').update(req.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
    sock.write('HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ' + accept + '\r\n\r\n');
    sockets.add(sock);
    let buf = Buffer.alloc(0), myRoom = null;
    sock.on('data', (chunk) => {
      buf = Buffer.concat([buf, chunk]);
      while (buf.length >= 2) {
        const opcode = buf[0] & 0x0f, masked = (buf[1] & 0x80) !== 0;
        let len = buf[1] & 0x7f, off = 2;
        if (len === 126) { if (buf.length < 4) return; len = buf.readUInt16BE(2); off = 4; }
        else if (len === 127) { if (buf.length < 10) return; len = Number(buf.readBigUInt64BE(2)); off = 10; }
        const need = off + (masked ? 4 : 0) + len;
        if (buf.length < need) return;
        let payload = buf.subarray(off + (masked ? 4 : 0), need);
        if (masked) {
          const mask = buf.subarray(off, off + 4);
          payload = Buffer.from(payload);
          for (let i = 0; i < payload.length; i++) payload[i] ^= mask[i & 3];
        }
        buf = buf.subarray(need);
        if (opcode === 8) { sock.end(); return; }
        if (opcode !== 1) continue;
        let m;
        try { m = JSON.parse(payload.toString('utf8')); } catch { continue; }
        if (m.t === 'join' && m.room) { myRoom = m.room; if (!rooms.has(myRoom)) rooms.set(myRoom, new Set()); rooms.get(myRoom).add(sock); }
        else if (m.t === 'msg' && m.room) for (const p of rooms.get(m.room) || []) if (p !== sock) sendFrame(p, JSON.stringify({ room: m.room, msg: m.msg }));
      }
    });
    sock.on('close', () => { sockets.delete(sock); if (myRoom) rooms.get(myRoom)?.delete(sock); });
    sock.on('error', () => { sockets.delete(sock); if (myRoom) rooms.get(myRoom)?.delete(sock); });
  });
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve({
    url: `ws://127.0.0.1:${server.address().port}`,
    close: () => new Promise((r) => { for (const s of sockets) s.destroy(); server.close(r); })
  })));
}
