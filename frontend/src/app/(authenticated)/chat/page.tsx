"use client"

import { useState, useEffect, useRef } from "react"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Card, CardContent } from "@/components/ui/card"
import { api } from "@/lib/api-client"
import { Plus, Send, MessageSquare, Trash2 } from "lucide-react"
import { cn } from "@/lib/utils"

interface Conversation {
  id: string
  title: string
  created_at: string
  message_count?: number
}

interface Message {
  id: string
  role: "user" | "assistant"
  content: string
  created_at: string
}

export default function ChatPage() {
  const [conversations, setConversations] = useState<Conversation[]>([])
  const [activeId, setActiveId] = useState<string | null>(null)
  const [messages, setMessages] = useState<Message[]>([])
  const [input, setInput] = useState("")
  const [sending, setSending] = useState(false)
  const messagesEndRef = useRef<HTMLDivElement>(null)

  useEffect(() => { loadConversations() }, [])

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: "smooth" })
  }, [messages])

  async function loadConversations() {
    try {
      const res = await api<{ conversations: Conversation[] }>("/chat")
      setConversations(res.conversations || [])
    } catch { /* ignore */ }
  }

  async function loadMessages(convId: string) {
    try {
      const res = await api<{ messages: Message[] }>(`/chat/${convId}/messages`)
      setMessages(res.messages || [])
    } catch { /* ignore */ }
  }

  async function handleNewChat() {
    try {
      const res = await api<{ conversation: Conversation }>("/chat", {
        method: "POST",
        body: JSON.stringify({ title: "New Chat" }),
      })
      setConversations((prev) => [res.conversation, ...prev])
      setActiveId(res.conversation.id)
      setMessages([])
    } catch { /* ignore */ }
  }

  function selectConversation(id: string) {
    setActiveId(id)
    loadMessages(id)
  }

  async function handleSend(e: React.FormEvent) {
    e.preventDefault()
    if (!input.trim() || !activeId || sending) return

    const userMsg: Message = {
      id: "temp-" + Date.now(),
      role: "user",
      content: input.trim(),
      created_at: new Date().toISOString(),
    }
    setMessages((prev) => [...prev, userMsg])
    setInput("")
    setSending(true)

    try {
      const res = await api<{ message: Message }>(
        `/chat/${activeId}/messages`,
        { method: "POST", body: JSON.stringify({ content: input.trim() }) },
      )
      setMessages((prev) => [...prev.filter((m) => m.id !== userMsg.id), userMsg, res.message])
    } catch {
      setMessages((prev) => prev.filter((m) => m.id !== userMsg.id))
    } finally {
      setSending(false)
    }
  }

  async function handleDelete(convId: string) {
    try {
      await api(`/chat/${convId}`, { method: "DELETE" })
      setConversations((prev) => prev.filter((c) => c.id !== convId))
      if (activeId === convId) {
        setActiveId(null)
        setMessages([])
      }
    } catch { /* ignore */ }
  }

  return (
    <div className="flex h-[calc(100vh-var(--header-height)-2rem)] gap-4">
      <div className="w-72 shrink-0 flex flex-col gap-2">
        <Button onClick={handleNewChat} className="w-full justify-start gap-2">
          <Plus className="size-4" /> New Chat
        </Button>
        <div className="flex-1 overflow-y-auto space-y-1">
          {conversations.length === 0 && (
            <p className="text-sm text-muted-foreground p-2">No conversations yet.</p>
          )}
          {conversations.map((conv) => (
            <div
              key={conv.id}
              className={cn(
                "flex items-center justify-between rounded-md p-2 cursor-pointer hover:bg-muted group",
                activeId === conv.id && "bg-muted",
              )}
              onClick={() => selectConversation(conv.id)}
            >
              <div className="flex items-center gap-2 min-w-0">
                <MessageSquare className="size-4 shrink-0 text-muted-foreground" />
                <span className="text-sm truncate">{conv.title}</span>
              </div>
              <Button
                variant="ghost"
                size="icon"
                className="size-6 opacity-0 group-hover:opacity-100 shrink-0"
                onClick={(e) => { e.stopPropagation(); handleDelete(conv.id) }}
              >
                <Trash2 className="size-3" />
              </Button>
            </div>
          ))}
        </div>
      </div>

      <div className="flex-1 flex flex-col">
        {!activeId ? (
          <div className="flex-1 flex items-center justify-center text-muted-foreground">
            <p>Select a conversation or start a new chat.</p>
          </div>
        ) : (
          <>
            <div className="flex-1 overflow-y-auto space-y-4 p-4">
              {messages.length === 0 && (
                <div className="flex items-center justify-center h-full text-muted-foreground">
                  <p>Send a message to start the conversation.</p>
                </div>
              )}
              {messages.map((msg) => (
                <div key={msg.id} className={cn("flex", msg.role === "user" ? "justify-end" : "justify-start")}>
                  <div
                    className={cn(
                      "max-w-[75%] rounded-lg px-4 py-2",
                      msg.role === "user"
                        ? "bg-primary text-primary-foreground"
                        : "bg-muted",
                    )}
                  >
                    <p className="text-sm whitespace-pre-wrap">{msg.content}</p>
                    <p className="text-xs mt-1 opacity-60">
                      {new Date(msg.created_at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}
                    </p>
                  </div>
                </div>
              ))}
              {sending && (
                <div className="flex justify-start">
                  <div className="max-w-[75%] rounded-lg px-4 py-2 bg-muted">
                    <p className="text-sm text-muted-foreground">Thinking...</p>
                  </div>
                </div>
              )}
              <div ref={messagesEndRef} />
            </div>
            <form onSubmit={handleSend} className="flex gap-2 border-t p-4">
              <Input
                value={input}
                onChange={(e) => setInput(e.target.value)}
                placeholder="Type a message..."
                disabled={sending}
                className="flex-1"
              />
              <Button type="submit" disabled={!input.trim() || sending}>
                <Send className="size-4" />
              </Button>
            </form>
          </>
        )}
      </div>
    </div>
  )
}
