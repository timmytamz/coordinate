const QUIET_BORDER = 2;

export function QrPicture({ picture }: { picture: boolean[][] }) {
  const size = picture.length + QUIET_BORDER * 2;
  const squares = picture.flatMap((row, y) => row.map((isDark, x) => (isDark ? `M${x + QUIET_BORDER} ${y + QUIET_BORDER}h1v1h-1z` : ""))).join("");
  return (
    <svg role="img" aria-label="QR code for your authenticator app" className="qr-picture" viewBox={`0 0 ${size} ${size}`} shapeRendering="crispEdges">
      <rect width={size} height={size} fill="#ffffff" />
      <path d={squares} fill="currentColor" />
    </svg>
  );
}
