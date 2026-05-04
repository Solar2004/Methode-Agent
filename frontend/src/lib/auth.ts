import type { MemberProfile } from "./types"
import { api, setSessionToken, clearSessionToken } from "./api-client"

export async function login(
  username: string,
  pin: string,
): Promise<{ member: MemberProfile; session_token: string }> {
  const res = await api<{ member: MemberProfile; session_token: string }>(
    "/auth/login",
    { method: "POST", body: JSON.stringify({ username, pin }) },
  )
  setSessionToken(res.session_token)
  return res
}

export async function logout(): Promise<void> {
  try {
    await api("/auth/logout", { method: "POST" })
  } catch {
    // ignore — clear token regardless
  }
  clearSessionToken()
}

export async function getSession(): Promise<{ member: MemberProfile | null }> {
  return api("/auth/session")
}

export async function listLoginMembers(): Promise<{
  members: { id: string; name: string; role: string }[]
}> {
  return api("/auth/members")
}
