// Reload-availability gate.
//
// The gateway allows `POST /admin/reload` when:
//   - the caller is on loopback, OR
//   - `gateway.allow_remote_admin = true` (optionally with bearer auth
//     when pairing is enabled)
//
// The web client can't read `allow_remote_admin`, so we always show the
// reload button and let the gateway reject unauthenticated requests. The
// error response surfaces a clear message explaining how to enable it.

/**
 * True when the page is served from a loopback origin. The gateway always
 * permits reload from loopback, regardless of pairing or remote-admin config.
 */
export function isLoopbackHost(): boolean {
  const host = window.location.hostname;
  if (LOOPBACK_HOSTNAMES.has(host)) return true;
  return host.endsWith('.localhost');
}

const LOOPBACK_HOSTNAMES = new Set([
  'localhost',
  '127.0.0.1',
  '::1',
  '[::1]',
]);

/**
 * Whether the in-UI "Reload daemon" action is expected to succeed.
 *
 * Always returns true — the gateway's own admission gate handles
 * authorization. If the request would be rejected, the gateway returns
 * a clear error with instructions.
 */
export function useReloadAvailable(): boolean {
  return true;
}
