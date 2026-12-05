import { useCallback, useEffect, useRef, useState } from 'react'

let apiPromise = null
const YOUTUBE_API_URL = 'https://www.youtube.com/iframe_api'
const API_LOAD_TIMEOUT = 15000
const PLAYER_READY_TIMEOUT = 15000
const PLAYER_START_TIMEOUT = 8000

function loadYouTubeApi() {
  if (window.YT && window.YT.Player) {
    return Promise.resolve(window.YT)
  }
  if (!apiPromise) {
    apiPromise = new Promise((resolve, reject) => {
      let settled = false
      let timeoutId
      let createdScript = false
      let tag = document.querySelector(`script[src="${YOUTUBE_API_URL}"]`)
      const previousHandler = window.onYouTubeIframeAPIReady

      const cleanup = () => {
        window.clearTimeout(timeoutId)
        if (window.onYouTubeIframeAPIReady === handleReady) {
          window.onYouTubeIframeAPIReady = previousHandler || null
        }
        tag?.removeEventListener('error', handleError)
      }

      const fail = (message) => {
        if (settled) return
        settled = true
        cleanup()
        if (createdScript) tag?.remove()
        reject(new Error(message))
      }

      const handleReady = () => {
        if (settled) return
        if (!window.YT?.Player) {
          fail('O YouTube carregou sem inicializar o player.')
          return
        }
        settled = true
        cleanup()
        try {
          if (typeof previousHandler === 'function') previousHandler()
        } catch {
          // A inicialização do player não deve depender de handlers externos.
        }
        resolve(window.YT)
      }

      const handleError = () => {
        fail('Não foi possível carregar a API do YouTube. Verifique sua conexão e tente novamente.')
      }

      window.onYouTubeIframeAPIReady = handleReady
      timeoutId = window.setTimeout(() => {
        fail('O YouTube demorou para responder. Verifique sua conexão e tente novamente.')
      }, API_LOAD_TIMEOUT)

      if (!tag) {
        tag = document.createElement('script')
        tag.src = YOUTUBE_API_URL
        tag.async = true
        createdScript = true
      }
      tag.addEventListener('error', handleError, { once: true })
      if (createdScript) document.head.appendChild(tag)
    })
      .catch((error) => {
        apiPromise = null
        throw error
      })
  }
  return apiPromise
}

const ERROR_MESSAGES = {
  2: 'O parâmetro do vídeo é inválido.',
  5: 'Erro interno do player (HTML5).',
  100: 'Vídeo não encontrado ou removido — URL desatualizada.',
  101: 'O vídeo não permite incorporação.',
  150: 'O vídeo não permite incorporação.',
  153: 'O YouTube não identificou a origem desta página. Verifique a configuração do domínio no deploy.',
  blocked: 'A reprodução foi bloqueada neste navegador.',
}

function describeError(code) {
  return ERROR_MESSAGES[code] || 'Não foi possível reproduzir este vídeo.'
}

export function useYouTubePlayer(containerId, videoId, initialVolume, enabled = true) {
  const playerRef = useRef(null)
  const playAttemptTimeoutRef = useRef(null)
  const volumeRef = useRef(initialVolume)
  const [reloadKey, setReloadKey] = useState(0)
  const [isReady, setIsReady] = useState(false)
  const [isPlaying, setIsPlaying] = useState(false)
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState(null)

  volumeRef.current = initialVolume

  useEffect(() => {
    if (!enabled) {
      setIsLoading(false)
      setError(null)
      setIsReady(false)
      setIsPlaying(false)
      return
    }

    const frame = document.getElementById(containerId)
    if (!frame) return

    let cancelled = false
    let player = null
    let gestureHandler = null
    let readyTimeoutId

    const clearReadyTimeout = () => {
      window.clearTimeout(readyTimeoutId)
      readyTimeoutId = null
    }

    const clearPlayAttemptTimeout = () => {
      window.clearTimeout(playAttemptTimeoutRef.current)
      playAttemptTimeoutRef.current = null
    }

    const detachGestures = () => {
      if (gestureHandler) {
        window.removeEventListener('pointerdown', gestureHandler)
        gestureHandler = null
      }
    }

    // Remove iframes antigos para evitar acumular players no mesmo container
    // (útil em StrictMode ou trocas rápidas de estação).
    frame.innerHTML = ''
    setIsLoading(true)
    setError(null)
    setIsReady(false)
    setIsPlaying(false)

    loadYouTubeApi()
      .then((YT) => {
        if (cancelled) return

        readyTimeoutId = window.setTimeout(() => {
          if (cancelled) return
          setIsLoading(false)
          setError('O player do YouTube não respondeu. Tente novamente ou abra o vídeo no YouTube.')
        }, PLAYER_READY_TIMEOUT)

        // Browsers bloqueiam autoplay com som no primeiro acesso. O primeiro
        // gesto real do usuário (clique/toque fora dos controles) libera a
        // reprodução de forma confiável; depois disso o autoplay funciona.
        const startOnGesture = (event) => {
          const interactive = event.target.closest(
            '.ctl-btn, .env-chip, .yt-link, .volume-slider, .player-overlay-play, .player-overlay-error',
          )
          if (interactive) return
          const player = playerRef.current
          if (!player || typeof player.getPlayerState !== 'function') return
          if (player.getPlayerState() !== 1) {
            try {
              player.playVideo()
            } catch {
              // sem efeito
            }
          }
          detachGestures()
        }

        gestureHandler = startOnGesture
        window.addEventListener('pointerdown', startOnGesture)

        player = new YT.Player(containerId, {
          videoId,
          playerVars: {
            autoplay: 1,
            loop: 1,
            playlist: videoId,
            controls: 0,
            rel: 0,
            modestbranding: 1,
            iv_load_policy: 3,
            playsinline: 1,
            origin: window.location.origin,
          },
          events: {
            onReady: (event) => {
              if (cancelled) return
              clearReadyTimeout()
              player = event.target
              playerRef.current = player
              try {
                player.setVolume(volumeRef.current)
                player.playVideo()
              } catch {
                // Autoplay com som pode ser bloqueado pelo navegador:
                // o overlay de play aparece e o usuário inicia manualmente.
              }
              setIsReady(true)
              setIsLoading(false)
            },
            onStateChange: (event) => {
              if (cancelled) return
              if (event.data === YT.PlayerState.PLAYING) {
                clearPlayAttemptTimeout()
              }
              setIsPlaying(event.data === YT.PlayerState.PLAYING)
            },
            onError: (event) => {
              if (cancelled) return
              clearReadyTimeout()
              clearPlayAttemptTimeout()
              setIsLoading(false)
              setError(describeError(event.data))
            },
          },
        })
      })
      .catch((loadError) => {
        clearReadyTimeout()
        if (!cancelled) {
          setIsLoading(false)
          setError(loadError.message || 'Não foi possível carregar o player do YouTube.')
        }
      })

    return () => {
      cancelled = true
      clearReadyTimeout()
      clearPlayAttemptTimeout()
      detachGestures()
      if (player && typeof player.destroy === 'function') {
        player.destroy()
      }
      player = null
      playerRef.current = null
    }
  }, [containerId, enabled, videoId, reloadKey])

  const setVolume = useCallback((level) => {
    volumeRef.current = level
    const player = playerRef.current
    if (player && typeof player.setVolume === 'function') {
      player.setVolume(level)
    }
  }, [])

  const togglePlay = useCallback(() => {
    const player = playerRef.current
    if (!player || typeof player.getPlayerState !== 'function') return
    if (player.getPlayerState() === 1) {
      window.clearTimeout(playAttemptTimeoutRef.current)
      playAttemptTimeoutRef.current = null
      player.pauseVideo()
    } else {
      player.playVideo()
      window.clearTimeout(playAttemptTimeoutRef.current)
      playAttemptTimeoutRef.current = window.setTimeout(() => {
        if (playerRef.current !== player || player.getPlayerState() === 1) return
        player.pauseVideo()
        setIsLoading(false)
        setError('O vídeo não iniciou a reprodução. Use o ambiente local ou tente novamente.')
      }, PLAYER_START_TIMEOUT)
    }
  }, [])

  const retry = useCallback(() => {
    setReloadKey((key) => key + 1)
  }, [])

  return { isReady, isPlaying, isLoading, error, setVolume, togglePlay, retry }
}