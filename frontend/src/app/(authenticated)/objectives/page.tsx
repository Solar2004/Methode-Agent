"use client"

import { useState, useEffect } from "react"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Textarea } from "@/components/ui/textarea"
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Badge } from "@/components/ui/badge"
import { api } from "@/lib/api-client"
import type { Objective, ScheduledBlock } from "@/lib/types"
import { Plus, Target, Calendar } from "lucide-react"

export default function ObjectivesPage() {
  const [objectives, setObjectives] = useState<Objective[]>([])
  const [schedule, setSchedule] = useState<ScheduledBlock[]>([])
  const [open, setOpen] = useState(false)
  const [form, setForm] = useState({ title: "", description: "", category: "personal", priority: "3", target_date: "" })
  const filter = "active"

  useEffect(() => { loadAll() }, [])

  async function loadAll() {
    try {
      const [o, s] = await Promise.all([
        api<{ objectives: Objective[] }>(`/objectives?status=${filter}`),
        api<{ schedule: { daily_tasks: ScheduledBlock[] } }>("/objectives/:id/schedule"),
      ])
      setObjectives(o.objectives)
      setSchedule(s.schedule.daily_tasks)
    } catch { /* ignore */ }
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault()
    try {
      await api("/objectives", {
        method: "POST",
        body: JSON.stringify({ ...form, member_id: "current" }),
      })
      setOpen(false)
      setForm({ title: "", description: "", category: "personal", priority: "3", target_date: "" })
      const res = await api<{ objectives: Objective[] }>(`/objectives?status=${filter}`)
      setObjectives(res.objectives)
    } catch { /* ignore */ }
  }

  async function toggleStatus(obj: Objective) {
    const newStatus = obj.status === "active" ? "paused" : obj.status === "paused" ? "active" : "paused"
    try {
      await api(`/objectives/${obj.id}`, { method: "PUT", body: JSON.stringify({ status: newStatus }) })
      const res = await api<{ objectives: Objective[] }>(`/objectives?status=${filter}`)
      setObjectives(res.objectives)
    } catch { /* ignore */ }
  }

  async function markComplete(blockId: string) {
    try {
      await api(`/schedule/${blockId}`, { method: "PUT", body: JSON.stringify({ is_completed: true }) })
      setSchedule((prev) =>
        prev.map((b) => (b.id === blockId ? { ...b, is_completed: true } : b))
      )
    } catch { /* ignore */ }
  }

  const CATEGORIES = ["language", "fitness", "finance", "education", "health", "career", "personal"]

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Objectives</h1>
          <p className="text-muted-foreground">Track goals with agent-powered schedules.</p>
        </div>
        <Dialog open={open} onOpenChange={setOpen}>
          <DialogTrigger render={<Button size="sm" />}><Plus /> New Objective</DialogTrigger>
          <DialogContent>
            <DialogHeader><DialogTitle>Create Objective</DialogTitle></DialogHeader>
            <form onSubmit={handleSubmit} className="space-y-4">
              <div className="space-y-2"><Label>Title</Label><Input value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} required /></div>
              <div className="space-y-2"><Label>Description</Label><Textarea value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })} /></div>
              <div className="space-y-2">
                <Label>Category</Label>
                <Select value={form.category} onValueChange={(v) => setForm({ ...form, category: v ?? "personal" })}>
                  <SelectTrigger><SelectValue /></SelectTrigger>
                  <SelectContent>{CATEGORIES.map((c) => <SelectItem key={c} value={c}>{c.charAt(0).toUpperCase() + c.slice(1)}</SelectItem>)}</SelectContent>
                </Select>
              </div>
              <div className="space-y-2"><Label>Priority (1-5)</Label><Input type="number" min="1" max="5" value={form.priority} onChange={(e) => setForm({ ...form, priority: e.target.value })} /></div>
              <div className="space-y-2"><Label>Target Date</Label><Input type="date" value={form.target_date} onChange={(e) => setForm({ ...form, target_date: e.target.value })} /></div>
              <Button type="submit" className="w-full">Create</Button>
            </form>
          </DialogContent>
        </Dialog>
      </div>

      <div className="grid gap-6 md:grid-cols-2">
        <Card>
          <CardHeader><CardTitle><Target className="inline size-5 mr-2" />Active Objectives</CardTitle></CardHeader>
          <CardContent className="space-y-3">
            {objectives.length === 0 ? (
              <p className="text-muted-foreground text-sm">No objectives yet.</p>
            ) : (
              objectives.map((obj) => (
                <div key={obj.id} className="border rounded-lg p-3 space-y-2">
                  <div className="flex items-center justify-between">
                    <div>
                      <p className="font-medium">{obj.title}</p>
                      <div className="flex gap-2 mt-1">
                        <Badge variant="outline" className="capitalize text-xs">{obj.category}</Badge>
                        <span className="text-xs text-muted-foreground">P{obj.priority}</span>
                      </div>
                    </div>
                    <Button variant="ghost" size="sm" onClick={() => toggleStatus(obj)}>
                      {obj.status === "active" ? "Pause" : "Resume"}
                    </Button>
                  </div>
                  <div className="flex items-center gap-2">
                    <div className="flex-1 h-2 bg-muted rounded-full overflow-hidden">
                      <div className="h-full bg-primary rounded-full transition-all" style={{ width: `${obj.progress_pct}%` }} />
                    </div>
                    <span className="text-sm text-muted-foreground">{obj.progress_pct.toFixed(0)}%</span>
                  </div>
                </div>
              ))
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader><CardTitle><Calendar className="inline size-5 mr-2" />Today&apos;s Schedule</CardTitle></CardHeader>
          <CardContent className="space-y-2">
            {schedule.length === 0 ? (
              <p className="text-muted-foreground text-sm">No tasks scheduled today.</p>
            ) : (
              schedule.map((block) => (
                <div key={block.id} className="flex items-center justify-between border-b py-2">
                  <div>
                    <p className="font-medium">{block.activity}</p>
                    <p className="text-xs text-muted-foreground">{block.start_time ?? "Anytime"} &middot; {block.duration_minutes}min</p>
                  </div>
                  <Button variant={block.is_completed ? "ghost" : "outline"} size="sm" onClick={() => markComplete(block.id)}>
                    {block.is_completed ? "Done" : "Complete"}
                  </Button>
                </div>
              ))
            )}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}
