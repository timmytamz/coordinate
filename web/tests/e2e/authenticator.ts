import { createHmac } from "node:crypto";

const BASE32 = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const SECONDS_PER_STEP = 30;
const CODE_MODULUS = 1_000_000;

function bytesFromBase32(key: string): Buffer {
  const bits = [...key.replace(/\s/g, "").toUpperCase()].map((letter) => BASE32.indexOf(letter).toString(2).padStart(5, "0")).join("");
  const wholeBytes = bits.match(/.{8}/g) ?? [];
  return Buffer.from(wholeBytes.map((byte) => parseInt(byte, 2)));
}

export function authenticatorCodeNow(key: string): string {
  const step = Buffer.alloc(8);
  step.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 1000 / SECONDS_PER_STEP)));
  const digest = createHmac("sha1", bytesFromBase32(key)).update(step).digest();
  const offset = digest[digest.length - 1] & 0x0f;
  const chunk = digest.readUInt32BE(offset) & 0x7fffffff;
  return String(chunk % CODE_MODULUS).padStart(6, "0");
}
