export class ApiError extends Error {
  constructor(
    public status: number,
    public body: { error?: { code: string; message: string } },
  ) {
    super(body.error?.message ?? `API error ${status}`)
    this.name = "ApiError"
  }
}

const SESSION_KEY = "methode_session_token"

export function getSessionToken(): string | null {
  if (typeof window === "undefined") return null
  return localStorage.getItem(SESSION_KEY)
}

export function setSessionToken(token: string): void {
  localStorage.setItem(SESSION_KEY, token)
}

export function clearSessionToken(): void {
  localStorage.removeItem(SESSION_KEY)
}

export async function api<T>(
  path: string,
  options?: RequestInit,
): Promise<T> {
  const token = getSessionToken()
  const headers: Record<string, string> = {
    ...(options?.headers as Record<string, string>),
  }
  if (token) {
    headers["Authorization"] = `Bearer ${token}`
  }
  if (options?.body instanceof FormData) {
    delete headers["Content-Type"]
  } else if (!headers["Content-Type"]) {
    headers["Content-Type"] = "application/json"
  }

  const res = await fetch(`/api/v1${path}`, {
    credentials: "include",
    headers,
    ...options,
  })
  if (!res.ok) {
    const body = await res.json().catch(() => ({}))
    throw new ApiError(res.status, body)
  }
  if (res.status === 204) return undefined as T
  return res.json()
}
