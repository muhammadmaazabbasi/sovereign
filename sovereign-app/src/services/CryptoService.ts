// STUB — Will be replaced with real Rust FFI calls by Agent 3
export const CryptoService = {
  generateIdentity: async () => ({ fingerprint: "STUB-XXXX" }),
  encryptAndSend: async (_to: string, _msg: string) => {},
  fetchAndDecrypt: async (_sessionId: string) => [] as string[],
  triggerPanicWipe: async (): Promise<never> => { throw new Error("STUB") },
}