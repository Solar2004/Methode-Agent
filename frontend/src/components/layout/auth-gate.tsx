"use client"

import { useAuth } from "@/hooks/use-auth"
import { useRouter } from "next/navigation"
import { useEffect } from "react"

export function AuthGate({ children }: { children: React.ReactNode }) {
  const { member, loading } = useAuth()
  const router = useRouter()

  useEffect(() => {
    if (!loading && !member) {
      router.push("/login")
    }
  }, [loading, member, router])

  if (loading) {
    return (
      <div className="flex min-h-svh items-center justify-center">
        <div className="text-muted-foreground">Loading...</div>
      </div>
    )
  }

  if (!member) return null

  return <>{children}</>
}
