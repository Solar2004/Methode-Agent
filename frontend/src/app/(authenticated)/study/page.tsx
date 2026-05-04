"use client"

import { useState, useEffect } from "react"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Textarea } from "@/components/ui/textarea"
import { api } from "@/lib/api-client"
import type { StudyPlan, Lesson } from "@/lib/types"
import { Plus, BookOpen, Play } from "lucide-react"

export default function StudyPage() {
  const [plans, setPlans] = useState<StudyPlan[]>([])
  const [selectedPlan, setSelectedPlan] = useState<StudyPlan | null>(null)
  const [lessons, setLessons] = useState<Lesson[]>([])
  const [open, setOpen] = useState(false)
  const [form, setForm] = useState({ subject: "", goal: "", duration_weeks: "8", materials: "" })

  useEffect(() => { loadPlans() }, [])

  async function loadPlans() {
    try {
      const res = await api<{ plans: StudyPlan[] }>("/study")
      setPlans(res.plans)
    } catch { /* ignore */ }
  }

  async function loadLessons(planId: string) {
    try {
      const res = await api<{ lessons: Lesson[] }>(`/study/plan/${planId}/lessons`)
      setLessons(res.lessons)
    } catch { /* ignore */ }
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault()
    try {
      await api("/study/plan", {
        method: "POST",
        body: JSON.stringify({
          member_id: "current",
          subject: form.subject,
          goal: form.goal,
          duration_weeks: parseInt(form.duration_weeks),
          materials: form.materials.split("\n").filter(Boolean),
        }),
      })
      setOpen(false)
      setForm({ subject: "", goal: "", duration_weeks: "8", materials: "" })
      await loadPlans()
    } catch { /* ignore */ }
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Study</h1>
          <p className="text-muted-foreground">Learning plans with agent-delivered materials.</p>
        </div>
        <Dialog open={open} onOpenChange={setOpen}>
          <DialogTrigger render={<Button size="sm" />}><Plus /> New Plan</DialogTrigger>
          <DialogContent>
            <DialogHeader><DialogTitle>Create Study Plan</DialogTitle></DialogHeader>
            <form onSubmit={handleSubmit} className="space-y-4">
              <div className="space-y-2"><Label>Subject</Label><Input value={form.subject} onChange={(e) => setForm({ ...form, subject: e.target.value })} required /></div>
              <div className="space-y-2"><Label>Goal</Label><Input value={form.goal} onChange={(e) => setForm({ ...form, goal: e.target.value })} required /></div>
              <div className="space-y-2"><Label>Duration (weeks)</Label><Input type="number" min="1" max="52" value={form.duration_weeks} onChange={(e) => setForm({ ...form, duration_weeks: e.target.value })} /></div>
              <div className="space-y-2"><Label>Materials (one per line)</Label><Textarea value={form.materials} onChange={(e) => setForm({ ...form, materials: e.target.value })} placeholder="Book titles, URLs, resources..." /></div>
              <Button type="submit" className="w-full">Create</Button>
            </form>
          </DialogContent>
        </Dialog>
      </div>

      <div className="grid gap-6 md:grid-cols-2">
        <div className="space-y-4">
          {plans.map((plan) => (
            <Card key={plan.id} className={`cursor-pointer transition-colors ${selectedPlan?.id === plan.id ? "ring-2 ring-primary" : ""}`}
              onClick={() => { setSelectedPlan(plan); loadLessons(plan.id) }}>
              <CardHeader>
                <CardTitle className="flex items-center gap-2">
                  <BookOpen className="size-5" />
                  {plan.subject}
                </CardTitle>
              </CardHeader>
              <CardContent>
                <p className="text-sm text-muted-foreground mb-2">{plan.goal}</p>
                <div className="flex items-center gap-2">
                  <div className="flex-1 h-2 bg-muted rounded-full overflow-hidden">
                    <div className="h-full bg-primary rounded-full" style={{ width: `${plan.progress}%` }} />
                  </div>
                  <span className="text-sm text-muted-foreground">{plan.progress.toFixed(0)}%</span>
                </div>
                <p className="text-xs text-muted-foreground mt-1">{plan.duration_weeks} weeks</p>
              </CardContent>
            </Card>
          ))}
          {plans.length === 0 && (
            <p className="text-muted-foreground text-sm">No study plans yet.</p>
          )}
        </div>

        <Card>
          <CardHeader><CardTitle>
            {selectedPlan ? `${selectedPlan.subject} Lessons` : "Lessons"}
          </CardTitle></CardHeader>
          <CardContent>
            {!selectedPlan ? (
              <p className="text-muted-foreground text-sm">Select a plan to view lessons.</p>
            ) : lessons.length === 0 ? (
              <p className="text-muted-foreground text-sm">No lessons yet. The agent will create them.</p>
            ) : (
              <div className="space-y-2">
                {lessons.map((lesson, i) => (
                  <div key={lesson.id} className="flex items-center justify-between border-b py-2">
                    <div>
                      <p className="font-medium">{i + 1}. {lesson.title}</p>
                      <p className="text-xs text-muted-foreground line-clamp-1">{lesson.content}</p>
                    </div>
                    <Button variant="ghost" size="icon" disabled={!lesson.delivered}>
                      <Play className="size-4" />
                    </Button>
                  </div>
                ))}
              </div>
            )}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}
