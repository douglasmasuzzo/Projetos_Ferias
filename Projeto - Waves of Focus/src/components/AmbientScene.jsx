export default function AmbientScene({ environment }) {
  return (
    <div
      className={`ambient-scene ambient-scene--${environment.icon}`}
      role="img"
      aria-label={`Animação local do ambiente: ${environment.label}`}
    >
      <span className="ambient-scene__glow" aria-hidden="true" />
      <span className="ambient-scene__horizon" aria-hidden="true" />
      <span className="ambient-scene__motion" aria-hidden="true" />
    </div>
  )
}
