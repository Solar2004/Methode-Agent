"use client"

import { useState, useEffect } from "react"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { api } from "@/lib/api-client"
import type { DietConfig, FoodCategory, FoodItem, FoodLogEntry } from "@/lib/types"
import { Plus, Apple } from "lucide-react"

export default function DietPage() {
  const [config, setConfig] = useState<DietConfig | null>(null)
  const [foodCategories, setFoodCategories] = useState<FoodCategory[]>([])
  const [foodItems, setFoodItems] = useState<FoodItem[]>([])
  const [foodLog, setFoodLog] = useState<FoodLogEntry[]>([])
  const [logOpen, setLogOpen] = useState(false)
  const [logForm, setLogForm] = useState({ food_item_id: "", meal: "breakfast", serving_count: "1" })
  const [analysis, setAnalysis] = useState<{ benefits: string[]; risks: string[]; deficiencies: string[] } | null>(null)

  useEffect(() => {
    Promise.all([
      api<{ diet: DietConfig }>("/diet/config").then((r) => setConfig(r.diet)),
      api<{ categories: FoodCategory[] }>("/diet/food-categories").then((r) => setFoodCategories(r.categories)),
      api<{ entries: FoodLogEntry[] }>("/diet/food-log").then((r) => setFoodLog(r.entries)),
      api<typeof analysis>("/diet/analysis").then(setAnalysis).catch(() => {}),
    ]).catch(() => {})
  }, [])

  async function loadFoodItems(categoryId?: string) {
    const query = categoryId ? `?category_id=${categoryId}` : ""
    const res = await api<{ items: FoodItem[] }>(`/diet/food-items${query}`)
    setFoodItems(res.items)
  }

  useEffect(() => { loadFoodItems() }, [])

  async function handleLogSubmit(e: React.FormEvent) {
    e.preventDefault()
    try {
      await api("/diet/food-log", {
        method: "POST",
        body: JSON.stringify({
          ...logForm,
          serving_count: parseFloat(logForm.serving_count),
          logged_at: new Date().toISOString().split("T")[0],
        }),
      })
      setLogOpen(false)
      setLogForm({ food_item_id: "", meal: "breakfast", serving_count: "1" })
      const res = await api<{ entries: FoodLogEntry[] }>("/diet/food-log")
      setFoodLog(res.entries)
    } catch { /* ignore */ }
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Diet & Nutrition</h1>
          <p className="text-muted-foreground">Configure diet and track nutrition.</p>
        </div>
        <Dialog open={logOpen} onOpenChange={setLogOpen}>
          <DialogTrigger render={<Button size="sm" />}><Plus /> Log Food</DialogTrigger>
          <DialogContent>
            <DialogHeader><DialogTitle>Log Food</DialogTitle></DialogHeader>
            <form onSubmit={handleLogSubmit} className="space-y-4">
              <div className="space-y-2">
                <Label>Food Item</Label>
                <Select value={logForm.food_item_id} onValueChange={(v) => setLogForm({ ...logForm, food_item_id: v ?? "" })}>
                  <SelectTrigger><SelectValue placeholder="Select food" /></SelectTrigger>
                  <SelectContent>
                    {foodItems.filter((f) => f.is_active).map((f) => (
                      <SelectItem key={f.id} value={f.id}>{f.name} ({f.serving_size})</SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
              <div className="space-y-2">
                <Label>Meal</Label>
                <Select value={logForm.meal} onValueChange={(v) => setLogForm({ ...logForm, meal: v ?? "breakfast" })}>
                  <SelectTrigger><SelectValue /></SelectTrigger>
                  <SelectContent>
                    {["breakfast", "lunch", "dinner", "snack"].map((m) => (
                      <SelectItem key={m} value={m}>{m.charAt(0).toUpperCase() + m.slice(1)}</SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
              <div className="space-y-2">
                <Label>Servings</Label>
                <Input type="number" step="0.5" value={logForm.serving_count}
                  onChange={(e) => setLogForm({ ...logForm, serving_count: e.target.value })} />
              </div>
              <Button type="submit" className="w-full">Log</Button>
            </form>
          </DialogContent>
        </Dialog>
      </div>

      <div className="grid gap-6 md:grid-cols-2">
        <Card>
          <CardHeader><CardTitle>Diet Configuration</CardTitle></CardHeader>
          <CardContent>
            {config?.categories.map((cat) => (
              <div key={cat.category} className="flex items-center justify-between border-b py-2">
                <span className="capitalize">{cat.category}</span>
                <span className={cat.allowed ? "text-green-600" : "text-red-600"}>
                  {cat.allowed ? "Allowed" : "Restricted"}
                </span>
              </div>
            ))}
            {config?.fasting.enabled && (
              <div className="mt-4 text-sm text-muted-foreground">
                Fasting: {config.fasting.meals_per_day} meals, {config.fasting.fasting_hours}h window
              </div>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader><CardTitle>Today&apos;s Food Log</CardTitle></CardHeader>
          <CardContent>
            {foodLog.length === 0 ? (
              <p className="text-muted-foreground text-sm">Nothing logged today.</p>
            ) : (
              <div className="space-y-2">
                {foodLog.map((entry) => (
                  <div key={entry.id} className="flex items-center justify-between border-b py-1">
                    <div>
                      <p className="font-medium"><Apple className="inline size-3 mr-1" />{entry.food_name}</p>
                      <p className="text-xs text-muted-foreground capitalize">{entry.meal}</p>
                    </div>
                    <span className="text-sm">x{entry.serving_count}</span>
                  </div>
                ))}
              </div>
            )}
          </CardContent>
        </Card>
      </div>

      {analysis && (
        <div className="grid gap-6 md:grid-cols-3">
          <Card><CardHeader><CardTitle className="text-green-700">Benefits</CardTitle></CardHeader>
            <CardContent><ul className="list-disc list-inside text-sm space-y-1">
              {analysis.benefits.map((b, i) => <li key={i}>{b}</li>)}
            </ul></CardContent></Card>
          <Card><CardHeader><CardTitle className="text-amber-700">Risks</CardTitle></CardHeader>
            <CardContent><ul className="list-disc list-inside text-sm space-y-1">
              {analysis.risks.map((r, i) => <li key={i}>{r}</li>)}
            </ul></CardContent></Card>
          <Card><CardHeader><CardTitle className="text-red-700">Deficiencies</CardTitle></CardHeader>
            <CardContent><ul className="list-disc list-inside text-sm space-y-1">
              {analysis.deficiencies.map((d, i) => <li key={i}>{d}</li>)}
            </ul></CardContent></Card>
        </div>
      )}
    </div>
  )
}
