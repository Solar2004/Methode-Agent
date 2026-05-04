"use client"

import { SummaryCards } from "@/components/economy/summary-cards"
import { ExpenseTable } from "@/components/economy/expense-table"
import { ScanUpload } from "@/components/economy/scan-upload"

export default function EconomyPage() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold tracking-tight">Economy</h1>
        <p className="text-muted-foreground">Track expenses, scan bills, and optimize spending.</p>
      </div>
      <SummaryCards />
      <div className="grid gap-6 md:grid-cols-3">
        <div className="md:col-span-2">
          <ExpenseTable />
        </div>
        <div>
          <ScanUpload />
        </div>
      </div>
    </div>
  )
}
