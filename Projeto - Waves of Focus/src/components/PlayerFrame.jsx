import AmbientScene from './AmbientScene.jsx'
import { IconExternal, IconPause, IconPlay, IconRetry } from './icons.jsx'

export default function PlayerFrame({
  containerId,
  environment,
  isLoading,
  isReady,
  isPlaying,
  isFallback,
  localOnly,
  audioError,
  watchUrl,
  onPlay,
  onRetry,
}) {
  const showOverlay = !isFallback && !isPlaying && isReady
  const showLoading = isLoading && !isFallback

  return (
    <div className={`player-frame${isFallback ? ' player-frame-fallback' : ''}`} aria-busy={isLoading}>
      <div id={containerId} />
      {isFallback && <AmbientScene environment={environment} />}

      {showLoading && (
        <div className="player-overlay" role="status" aria-live="polite">
          <span className="spinner" aria-hidden="true" />
          <span className="overlay-text">Sintonizando a estação…</span>
        </div>
      )}

      {isFallback ? (
        <div className="player-overlay player-overlay-fallback" role="alert">
          <p className="overlay-title">Ambiente local</p>
          <p className="overlay-text">
            {localOnly
              ? 'Esta estação usa animação e áudio ambiente gerados neste dispositivo.'
              : 'O vídeo não pôde ser reproduzido. Esta estação continua com animação e áudio gerados neste dispositivo.'}
          </p>
          {audioError && <p className="overlay-text">{audioError}</p>}
          <div className="player-error-actions">
            <button type="button" className="ghost-btn" onClick={onPlay}>
              {isPlaying ? <IconPause width={16} height={16} /> : <IconPlay width={16} height={16} />}
              {isPlaying ? 'Pausar ambiente' : 'Iniciar ambiente'}
            </button>
            {!localOnly && (
              <>
                <button type="button" className="ghost-btn" onClick={onRetry}>
                  <IconRetry width={16} height={16} />
                  Tentar vídeo
                </button>
                <a className="ghost-btn" href={watchUrl} target="_blank" rel="noreferrer">
                  <IconExternal width={16} height={16} />
                  YouTube
                </a>
              </>
            )}
          </div>
        </div>
      ) : (
        showOverlay && (
          <button
            type="button"
            className="player-overlay player-overlay-play"
            onClick={onPlay}
            aria-label="Reproduzir vídeo"
          >
            <span className="big-play" aria-hidden="true">
              <IconPlay />
            </span>
            <span className="overlay-text">Pressione para reproduzir</span>
          </button>
        )
      )}
    </div>
  )
}