import { useCallback, useEffect, useRef, useState } from 'react'

const FILTER_FREQUENCIES = {
  'lofi-sky': 700,
  'rainy-city-night': 1200,
  'lofi-rain': 4200,
  'cyberpunk-rain': 1800,
}

export function useAmbientAudio(environmentId, volume, enabled) {
  const contextRef = useRef(null)
  const filterRef = useRef(null)
  const gainRef = useRef(null)
  const [isPlaying, setIsPlaying] = useState(false)
  const [audioError, setAudioError] = useState(null)

  const setVolume = useCallback((level) => {
    const gain = gainRef.current
    if (!gain || !contextRef.current) return

    gain.gain.setTargetAtTime(level / 100 * 0.18, contextRef.current.currentTime, 0.08)
  }, [])

  const play = useCallback(async () => {
    try {
      let context = contextRef.current
      if (!context) {
        if (!window.AudioContext) {
          throw new Error('Este navegador não oferece suporte ao áudio ambiente local.')
        }

        context = new window.AudioContext()
        const buffer = context.createBuffer(1, context.sampleRate * 2, context.sampleRate)
        const samples = buffer.getChannelData(0)
        for (let index = 0; index < samples.length; index += 1) {
          samples[index] = Math.random() * 2 - 1
        }

        const source = context.createBufferSource()
        const filter = context.createBiquadFilter()
        const gain = context.createGain()
        source.buffer = buffer
        source.loop = true
        filter.type = 'lowpass'
        filter.frequency.value = FILTER_FREQUENCIES[environmentId] || 1000
        source.connect(filter)
        filter.connect(gain)
        gain.connect(context.destination)
        gain.gain.value = volume / 100 * 0.18
        source.start()
        contextRef.current = context
        filterRef.current = filter
        gainRef.current = gain
      }

      await context.resume()
      setAudioError(null)
      setIsPlaying(true)
    } catch (error) {
      setAudioError(error instanceof Error ? error.message : 'Não foi possível iniciar o áudio ambiente.')
      setIsPlaying(false)
    }
  }, [environmentId, volume])

  const pause = useCallback(async () => {
    const context = contextRef.current
    if (!context) return

    try {
      await context.suspend()
      setIsPlaying(false)
    } catch (error) {
      setAudioError(error instanceof Error ? error.message : 'Não foi possível pausar o áudio ambiente.')
    }
  }, [])

  useEffect(() => {
    setVolume(volume)
  }, [setVolume, volume])

  useEffect(() => {
    const filter = filterRef.current
    const context = contextRef.current
    if (filter && context) {
      filter.frequency.setTargetAtTime(
        FILTER_FREQUENCIES[environmentId] || 1000,
        context.currentTime,
        0.12,
      )
    }
  }, [environmentId])

  useEffect(() => {
    if (!enabled) {
      void pause()
    }
  }, [enabled, pause])

  useEffect(() => {
    return () => {
      const context = contextRef.current
      if (context && context.state !== 'closed') {
        void context.close()
      }
    }
  }, [])

  return { isPlaying, audioError, play, pause, setVolume }
}
