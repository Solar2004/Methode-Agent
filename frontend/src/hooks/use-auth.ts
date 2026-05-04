"use client"

import { useCallback, useEffect, useState } from "react"
import type { MemberProfile } from "@/lib/types"
import { getSession, login, logout } from "@/lib/auth"
import { getSessionToken, clearSessionToken } from "@/lib/api-client"

export function useAuth() {
  const [member, setMember] = useState<MemberProfile | null>(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    const token = getSessionToken()
    if (!token) {
      setLoading(false)
      return
    }
    getSession()
      .then((res) => {
        if (res.member) {
          setMember(res.member)
        } else {
          clearSessionToken()
        }
      })
      .catch(() => {
        clearSessionToken()
        setMember(null)
      })
      .finally(() => setLoading(false))
  }, [])

  const signIn = useCallback(
    async (username: string, pin: string) => {
      const res = await login(username, pin)
      setMember(res.member)
      return res
    },
    [],
  )

  const signOut = useCallback(async () => {
    await logout()
    setMember(null)
  }, [])

  return { member, loading, signIn, signOut, isAuthenticated: !!member }
}
