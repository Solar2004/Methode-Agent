"use client"

import { useEffect, useRef, useState } from "react"

export function usePolling<T>(
  fetcher: () => Promise<T>,
  intervalMs: number = 30000,
) {
  const [data, setData] = useState<T | null>(null)
  const [error, setError] = useState<Error | null>(null)
  const mountedRef = useRef(true)

  useEffect(() => {
    mountedRef.current = true

    const poll = async () => {
      try {
        const result = await fetcher()
        if (mountedRef.current) {
          setData(result)
          setError(null)
        }
      } catch (e) {
        if (mountedRef.current) {
          setError(e as Error)
        }
      }
    }

    poll()
    const interval = setInterval(poll, intervalMs)

    return () => {
      mountedRef.current = false
      clearInterval(interval)
    }
  }, [fetcher, intervalMs])

  return { data, error }
}
