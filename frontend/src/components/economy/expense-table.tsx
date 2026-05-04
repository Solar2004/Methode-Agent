"use client"

import { useState, useEffect } from "react"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { api } from "@/lib/api-client"
import type { Expense } from "@/lib/types"
import { Plus, Trash2 } from "lucide-react"

const CATEGORIES = [
  "base", "food", "transport", "hobbies", "savings",
  "investments", "utilitaries", "medical", "secures",
]

export function ExpenseTable() {
  const [expenses, setExpenses] = useState<Expense[]>([])
  const [loading, setLoading] = useState(true)
  const [open, setOpen] = useState(false)
  const [form, setForm] = useState({ category_name: "", amount: "", description: "", date: "" })

  useEffect(() => { loadExpenses() }, [])

  async function loadExpenses() {
    try {
      const data = await api<{ expenses: Expense[] }>("/economy/expenses")
      setExpenses(data.expenses)
    } catch { /* ignore */ }
    finally { setLoading(false) }
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault()
    try {
      await api("/economy/expenses", {
        method: "POST",
        body: JSON.stringify({
          category: form.category_name,
          amount: parseFloat(form.amount),
          description: form.description,
          date: form.date || new Date().toISOString().split("T")[0],
        }),
      })
      setOpen(false)
      setForm({ category_name: "", amount: "", description: "", date: "" })
      await loadExpenses()
    } catch { /* ignore */ }
  }

  async function handleDelete(id: string) {
    try {
      await api(`/economy/expenses/${id}`, { method: "DELETE" })
      setExpenses((prev) => prev.filter((e) => e.id !== id))
    } catch { /* ignore */ }
  }

  if (loading) return <div className="text-muted-foreground p-4">Loading expenses...</div>

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between">
        <CardTitle>Expenses</CardTitle>
        <Dialog open={open} onOpenChange={setOpen}>
          <DialogTrigger render={<Button size="sm" />}>
            <Plus /> Add Expense
          </DialogTrigger>
          <DialogContent>
            <DialogHeader>
              <DialogTitle>New Expense</DialogTitle>
            </DialogHeader>
            <form onSubmit={handleSubmit} className="space-y-4">
              <div className="space-y-2">
                <Label>Category</Label>
                <Select value={form.category_name} onValueChange={(v) => setForm({ ...form, category_name: v ?? "" })}>
                  <SelectTrigger>
                    <SelectValue placeholder="Select category" />
                  </SelectTrigger>
                  <SelectContent>
                    {CATEGORIES.map((c) => (
                      <SelectItem key={c} value={c}>{c.charAt(0).toUpperCase() + c.slice(1)}</SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
              <div className="space-y-2">
                <Label>Amount</Label>
                <Input type="number" step="0.01" value={form.amount} onChange={(e) => setForm({ ...form, amount: e.target.value })} required />
              </div>
              <div className="space-y-2">
                <Label>Description</Label>
                <Input value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })} required />
              </div>
              <div className="space-y-2">
                <Label>Date</Label>
                <Input type="date" value={form.date} onChange={(e) => setForm({ ...form, date: e.target.value })} />
              </div>
              <Button type="submit" className="w-full">Save</Button>
            </form>
          </DialogContent>
        </Dialog>
      </CardHeader>
      <CardContent>
        <div className="space-y-2">
          {expenses.length === 0 ? (
            <p className="text-muted-foreground text-sm">No expenses recorded yet.</p>
          ) : (
            expenses.map((expense) => (
              <div key={expense.id} className="flex items-center justify-between border-b py-2">
                <div>
                  <p className="font-medium">{expense.description}</p>
                  <p className="text-xs text-muted-foreground capitalize">{expense.category_name} &middot; {expense.date}</p>
                </div>
                <div className="flex items-center gap-2">
                  <span className="font-mono font-medium">${expense.amount.toFixed(2)}</span>
                  <Button variant="ghost" size="icon" onClick={() => handleDelete(expense.id)}>
                    <Trash2 className="size-4" />
                  </Button>
                </div>
              </div>
            ))
          )}
        </div>
      </CardContent>
    </Card>
  )
}
