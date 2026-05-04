"use client"

import { useState, useEffect } from "react"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { api } from "@/lib/api-client"

interface Summary {
  total_expenses: number
  by_category: Record<string, number>
  savings_rate: number
}

export function SummaryCards() {
  const [summary, setSummary] = useState<Summary | null>(null)

  useEffect(() => {
    api<Summary>("/economy/summary")
      .then(setSummary)
      .catch(() => {})
  }, [])

  if (!summary) return null

  const topCategory = Object.entries(summary.by_category)
    .sort(([, a], [, b]) => b - a)[0]

  return (
    <div className="grid gap-4 md:grid-cols-3">
      <Card>
        <CardHeader className="pb-2">
          <CardTitle className="text-sm text-muted-foreground">Total Expenses</CardTitle>
        </CardHeader>
        <CardContent>
          <p className="text-2xl font-bold">${summary.total_expenses.toFixed(2)}</p>
        </CardContent>
      </Card>
      <Card>
        <CardHeader className="pb-2">
          <CardTitle className="text-sm text-muted-foreground">Top Category</CardTitle>
        </CardHeader>
        <CardContent>
          {topCategory && (
            <>
              <p className="text-2xl font-bold capitalize">{topCategory[0]}</p>
              <p className="text-sm text-muted-foreground">${topCategory[1].toFixed(2)}</p>
            </>
          )}
        </CardContent>
      </Card>
      <Card>
        <CardHeader className="pb-2">
          <CardTitle className="text-sm text-muted-foreground">Savings Rate</CardTitle>
        </CardHeader>
        <CardContent>
          <p className="text-2xl font-bold">{summary.savings_rate.toFixed(1)}%</p>
        </CardContent>
      </Card>
    </div>
  )
}
