export function BrandLogo({ size = 34 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 64 64"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-label="PhotoSorter Logo"
    >
      <defs>
        <linearGradient id="ps-grad" x1="4" y1="4" x2="60" y2="60" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#2563EB" />
          <stop offset="100%" stopColor="#06B6D4" />
        </linearGradient>
      </defs>
      <rect x="2" y="2" width="60" height="60" rx="16" fill="url(#ps-grad)" />
      <rect x="7" y="7" width="50" height="50" rx="12" fill="#0B0F19" fillOpacity="0.92" />
      <circle cx="32" cy="32" r="13" stroke="#F0F9FF" strokeWidth="3.5" />
      <circle cx="32" cy="32" r="5" fill="#38BDF8" />
      <circle cx="47" cy="17" r="3" fill="#FBBF24" />
    </svg>
  );
}