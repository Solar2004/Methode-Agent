"use client"

import { useState, useEffect } from "react"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import Link from "next/link"
import { Plus, Dumbbell, Clock, Flame, Route } from "lucide-react"

interface ExerciseEntry {
  id: string
  member_id: string
  activity_type: string
  duration_minutes: number
  intensity: string
  calories_burned?: number
  notes?: string
  recorded_at: string
}

const EXERCISE_TYPES = [
  "Walking", "Running", "Cycling", "Swimming", "Yoga",
  "Strength Training", "Calisthenics", "Dance", "Sports",
  "HIIT", "Pilates", "Martial Arts", "Other",
]

export default function ExercisePage() {
  const [entries, setEntries] = useState<ExerciseEntry[]>([])
  const [loading, setLoading] = useState(true)
  const [open, setOpen] = useState(false)
  const [form, setForm] = useState({
    activity_type: "", duration_minutes: "", intensity: "moderate",
    calories_burned: "", notes: "", recorded_at: "",
  })

  useEffect(() => { loadEntries() }, [])

  async function loadEntries() {
    try {
      const res = await fetch("/api/v1/medical/members/current/metrics")
      const data = await res.json()
      setEntries(
        (data.metrics || [])
          .filter((m: { activity_minutes?: number }) => m.activity_minutes)
          .map((m: Record<string, unknown>) => ({
            id: m.id as string,
            member_id: m.member_id as string,
            activity_type: (m.activity_type as string) || "Exercise",
            duration_minutes: (m.activity_minutes as number) || 0,
            intensity: "moderate",
            calories_burned: undefined,
            notes: m.notes as string | undefined,
            recorded_at: m.recorded_at as string,
          }))
      )
    } catch { /* ignore */ }
    finally { setLoading(false) }
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault()
    try {
      const body = {
        activity_minutes: parseInt(form.duration_minutes),
        activity_type: form.activity_type,
        notes: form.notes || undefined,
        recorded_at: form.recorded_at || new Date().toISOString().split("T")[0],
      }
      await fetch("/api/v1/medical/members/current/metrics", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      })
      setOpen(false)
      setForm({ activity_type: "", duration_minutes: "", intensity: "moderate", calories_burned: "", notes: "", recorded_at: "" })
      await loadEntries()
    } catch { /* ignore */ }
  }

  const totalMinutes = entries.reduce((s, e) => s + e.duration_minutes, 0)
  const thisWeek = entries.filter((e) => {
    const d = new Date(e.recorded_at)
    const now = new Date()
    const weekAgo = new Date(now.getTime() - 7 * 24 * 60 * 60 * 1000)
    return d >= weekAgo
  })
  const weeklyMinutes = thisWeek.reduce((s, e) => s + e.duration_minutes, 0)

  if (loading) return <div className="text-muted-foreground p-4">Loading...</div>

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Exercise</h1>
          <p className="text-muted-foreground">Track and manage physical activity.</p>
          <div className="flex gap-2 mt-2">
            <Link href="/medical" className="text-sm text-muted-foreground hover:text-primary pb-1">Overview</Link>
            <Link href="/medical/exercise" className="text-sm font-medium text-primary border-b-2 border-primary pb-1">Exercise</Link>
          </div>
        </div>
        <Dialog open={open} onOpenChange={setOpen}>
          <DialogTrigger render={<Button size="sm" />}><Plus /> Log Exercise</DialogTrigger>
          <DialogContent>
            <DialogHeader><DialogTitle>Log Exercise</DialogTitle></DialogHeader>
            <form onSubmit={handleSubmit} className="space-y-4">
              <div className="space-y-2">
                <Label>Activity Type</Label>
                <Select value={form.activity_type} onValueChange={(v) => setForm({ ...form, activity_type: v ?? "" })}>
                  <SelectTrigger><SelectValue placeholder="Select activity" /></SelectTrigger>
                  <SelectContent>
                    {EXERCISE_TYPES.map((t) => <SelectItem key={t} value={t}>{t}</SelectItem>)}
                  </SelectContent>
                </Select>
              </div>
              <div className="space-y-2">
                <Label>Duration (minutes)</Label>
                <Input type="number" min="1" value={form.duration_minutes} onChange={(e) => setForm({ ...form, duration_minutes: e.target.value })} required />
              </div>
              <div className="space-y-2">
                <Label>Intensity</Label>
                <Select value={form.intensity} onValueChange={(v) => setForm({ ...form, intensity: v ?? "moderate" })}>
                  <SelectTrigger><SelectValue /></SelectTrigger>
                  <SelectContent>
                    <SelectItem value="low">Low</SelectItem>
                    <SelectItem value="moderate">Moderate</SelectItem>
                    <SelectItem value="high">High</SelectItem>
                  </SelectContent>
                </Select>
              </div>
              <div className="space-y-2">
                <Label>Date</Label>
                <Input type="date" value={form.recorded_at} onChange={(e) => setForm({ ...form, recorded_at: e.target.value })} />
              </div>
              <div className="space-y-2">
                <Label>Notes (optional)</Label>
                <Input value={form.notes} onChange={(e) => setForm({ ...form, notes: e.target.value })} />
              </div>
              <Button type="submit" className="w-full">Log</Button>
            </form>
          </DialogContent>
        </Dialog>
      </div>

      <div className="grid gap-4 md:grid-cols-3">
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-muted-foreground flex items-center gap-1">
              <Dumbbell className="size-4" /> Total Sessions
            </CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-2xl font-bold">{entries.length}</p>
          </CardContent>
        </Card>
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-muted-foreground flex items-center gap-1">
              <Clock className="size-4" /> This Week
            </CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-2xl font-bold">{weeklyMinutes} <span className="text-sm font-normal text-muted-foreground">min</span></p>
          </CardContent>
        </Card>
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-muted-foreground flex items-center gap-1">
              <Flame className="size-4" /> All Time
            </CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-2xl font-bold">{totalMinutes} <span className="text-sm font-normal text-muted-foreground">min</span></p>
          </CardContent>
        </Card>
      </div>

      <Card>
        <CardHeader><CardTitle>Exercise History</CardTitle></CardHeader>
        <CardContent>
          {entries.length === 0 ? (
            <p className="text-muted-foreground text-sm">No exercise logged yet. Start tracking!</p>
          ) : (
            <div className="space-y-2">
              {[...entries].reverse().map((entry) => (
                <div key={entry.id} className="flex items-center justify-between border-b py-2">
                  <div className="flex items-center gap-3">
                    <Dumbbell className="size-4 text-muted-foreground" />
                    <div>
                      <p className="font-medium">{entry.activity_type}</p>
                      <p className="text-xs text-muted-foreground">{entry.recorded_at}{entry.notes ? ` · ${entry.notes}` : ""}</p>
                    </div>
                  </div>
                  <div className="text-right">
                    <p className="font-mono font-medium">{entry.duration_minutes} min</p>
                    <p className="text-xs text-muted-foreground capitalize">{entry.intensity}</p>
                  </div>
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  )
}
