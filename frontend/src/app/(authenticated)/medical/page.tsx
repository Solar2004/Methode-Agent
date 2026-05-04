"use client"

import { useState, useEffect } from "react"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Badge } from "@/components/ui/badge"
import { api } from "@/lib/api-client"
import type { HealthMetrics, SicknessReport } from "@/lib/types"
import { Plus, Activity, Weight, Moon, Droplets, Dumbbell } from "lucide-react"
import Link from "next/link"

const METRIC_FIELDS = [
  { key: "weight_kg", label: "Weight (kg)", icon: Weight },
  { key: "height_cm", label: "Height (cm)", icon: Activity },
  { key: "sleep_hours", label: "Sleep (hours)", icon: Moon },
  { key: "water_ml", label: "Water (ml)", icon: Droplets },
]

export default function MedicalPage() {
  const [metrics, setMetrics] = useState<HealthMetrics[]>([])
  const [sickness, setSickness] = useState<SicknessReport[]>([])
  const [loading, setLoading] = useState(true)
  const [metricOpen, setMetricOpen] = useState(false)
  const [sickOpen, setSickOpen] = useState(false)
  const [form, setForm] = useState<Record<string, string>>({})
  const [sickForm, setSickForm] = useState({ symptoms: "", severity: "mild", notes: "" })
  const memberId = "current" // would come from auth context family member selector

  useEffect(() => { loadAll() }, [])

  async function loadAll() {
    try {
      const [m, s] = await Promise.all([
        api<{ metrics: HealthMetrics[] }>(`/medical/members/${memberId}/metrics`),
        api<{ reports: SicknessReport[] }>(`/medical/members/${memberId}/sickness`),
      ])
      setMetrics(m.metrics)
      setSickness(s.reports)
    } catch { /* ignore */ }
    finally { setLoading(false) }
  }

  async function handleMetricSubmit(e: React.FormEvent) {
    e.preventDefault()
    try {
      const body: Record<string, unknown> = { recorded_at: new Date().toISOString().split("T")[0] }
      Object.entries(form).forEach(([k, v]) => { if (v) body[k] = parseFloat(v) })
      await api(`/medical/members/${memberId}/metrics`, { method: "POST", body: JSON.stringify(body) })
      setMetricOpen(false)
      setForm({})
      await loadAll()
    } catch { /* ignore */ }
  }

  async function handleSickSubmit(e: React.FormEvent) {
    e.preventDefault()
    try {
      await api(`/medical/members/${memberId}/sickness`, {
        method: "POST",
        body: JSON.stringify({ ...sickForm, started_at: new Date().toISOString().split("T")[0] }),
      })
      setSickOpen(false)
      setSickForm({ symptoms: "", severity: "mild", notes: "" })
      await loadAll()
    } catch { /* ignore */ }
  }

  const latest = metrics[metrics.length - 1]

  if (loading) return <div className="text-muted-foreground p-4">Loading...</div>

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Medical Center</h1>
          <p className="text-muted-foreground">Track health metrics, sickness, and exercise.</p>
          <div className="flex gap-2 mt-2">
            <Link href="/medical" className="text-sm font-medium text-primary border-b-2 border-primary pb-1">Overview</Link>
            <Link href="/medical/exercise" className="text-sm text-muted-foreground hover:text-primary pb-1">Exercise</Link>
          </div>
        </div>
        <div className="flex gap-2">
          <Dialog open={metricOpen} onOpenChange={setMetricOpen}>
            <DialogTrigger render={<Button size="sm" />}><Plus /> Log Metric</DialogTrigger>
            <DialogContent>
              <DialogHeader><DialogTitle>Log Health Metric</DialogTitle></DialogHeader>
              <form onSubmit={handleMetricSubmit} className="space-y-4">
                {METRIC_FIELDS.map(({ key, label, icon: Icon }) => (
                  <div key={key} className="space-y-2">
                    <Label><Icon className="inline size-4 mr-1" />{label}</Label>
                    <Input type="number" step="0.1" value={form[key] ?? ""}
                      onChange={(e) => setForm({ ...form, [key]: e.target.value })} />
                  </div>
                ))}
                <Button type="submit" className="w-full">Save</Button>
              </form>
            </DialogContent>
          </Dialog>
          <Dialog open={sickOpen} onOpenChange={setSickOpen}>
            <DialogTrigger render={<Button variant="outline" size="sm" />}><Plus /> Report Sickness</DialogTrigger>
            <DialogContent>
              <DialogHeader><DialogTitle>Report Sickness</DialogTitle></DialogHeader>
              <form onSubmit={handleSickSubmit} className="space-y-4">
                <div className="space-y-2">
                  <Label>Symptoms</Label>
                  <Input value={sickForm.symptoms} onChange={(e) => setSickForm({ ...sickForm, symptoms: e.target.value })} required />
                </div>
                <div className="space-y-2">
                  <Label>Severity</Label>
                  <select className="w-full rounded-md border p-2" value={sickForm.severity}
                    onChange={(e) => setSickForm({ ...sickForm, severity: e.target.value })}>
                    <option value="mild">Mild</option>
                    <option value="moderate">Moderate</option>
                    <option value="severe">Severe</option>
                  </select>
                </div>
                <div className="space-y-2">
                  <Label>Notes</Label>
                  <Input value={sickForm.notes} onChange={(e) => setSickForm({ ...sickForm, notes: e.target.value })} />
                </div>
                <Button type="submit" className="w-full">Report</Button>
              </form>
            </DialogContent>
          </Dialog>
        </div>
      </div>

      {latest && (
        <div className="grid gap-4 md:grid-cols-4">
          <Card><CardHeader className="pb-2"><CardTitle className="text-sm text-muted-foreground">Weight</CardTitle></CardHeader>
            <CardContent><p className="text-2xl font-bold">{latest.weight_kg ?? "—"} <span className="text-sm font-normal text-muted-foreground">kg</span></p></CardContent></Card>
          <Card><CardHeader className="pb-2"><CardTitle className="text-sm text-muted-foreground">BMI</CardTitle></CardHeader>
            <CardContent><p className="text-2xl font-bold">{latest.bmi?.toFixed(1) ?? "—"}</p></CardContent></Card>
          <Card><CardHeader className="pb-2"><CardTitle className="text-sm text-muted-foreground">Sleep</CardTitle></CardHeader>
            <CardContent><p className="text-2xl font-bold">{latest.sleep_hours ?? "—"} <span className="text-sm font-normal text-muted-foreground">hrs</span></p></CardContent></Card>
          <Card><CardHeader className="pb-2"><CardTitle className="text-sm text-muted-foreground">Water</CardTitle></CardHeader>
            <CardContent><p className="text-2xl font-bold">{latest.water_ml ?? "—"} <span className="text-sm font-normal text-muted-foreground">ml</span></p></CardContent></Card>
        </div>
      )}

      <Card>
        <CardHeader><CardTitle>Sickness History</CardTitle></CardHeader>
        <CardContent>
          {sickness.length === 0 ? (
            <p className="text-muted-foreground text-sm">No sickness reports.</p>
          ) : (
            <div className="space-y-2">
              {sickness.map((s) => (
                <div key={s.id} className="flex items-center justify-between border-b py-2">
                  <div>
                    <p className="font-medium">{s.symptoms}</p>
                    <p className="text-xs text-muted-foreground">{s.started_at}{s.ended_at ? ` — ${s.ended_at}` : ""}</p>
                  </div>
                  <Badge variant={s.severity === "severe" ? "destructive" : s.severity === "moderate" ? "secondary" : "outline"}>
                    {s.severity}
                  </Badge>
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  )
}
