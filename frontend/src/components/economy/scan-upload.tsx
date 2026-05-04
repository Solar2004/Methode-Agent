"use client"

import { useState } from "react"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { api } from "@/lib/api-client"
import { Camera, Loader2 } from "lucide-react"

export function ScanUpload() {
  const [open, setOpen] = useState(false)
  const [loading, setLoading] = useState(false)
  const [result, setResult] = useState<{ amount: number; category: string; merchant: string; confidence: number } | null>(null)

  async function handleFileUpload(e: React.ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0]
    if (!file) return

    setLoading(true)
    setResult(null)
    try {
      const formData = new FormData()
      formData.append("image", file)
      const res = await api<{ parsed: typeof result }>("/economy/scan-bill", {
        method: "POST",
        body: formData,
        headers: {}, // let browser set content-type for multipart
      })
      setResult(res.parsed)
    } catch { /* ignore */ }
    finally { setLoading(false) }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Bill Scanner</CardTitle>
      </CardHeader>
      <CardContent>
        <Dialog open={open} onOpenChange={setOpen}>
          <DialogTrigger render={<Button variant="outline" className="w-full" />}>
            <Camera /> Scan Bill
          </DialogTrigger>
          <DialogContent>
            <DialogHeader>
              <DialogTitle>Scan a Bill</DialogTitle>
            </DialogHeader>
            <div className="space-y-4">
              <Input type="file" accept="image/*" capture="environment" onChange={handleFileUpload} />
              {loading && (
                <div className="flex items-center gap-2 text-muted-foreground">
                  <Loader2 className="size-4 animate-spin" />
                  Processing...
                </div>
              )}
              {result && (
                <div className="rounded-lg border p-4 space-y-1">
                  <p><span className="font-medium">Amount:</span> ${result.amount.toFixed(2)}</p>
                  <p><span className="font-medium">Category:</span> {result.category}</p>
                  <p><span className="font-medium">Merchant:</span> {result.merchant}</p>
                  <p><span className="font-medium">Confidence:</span> {(result.confidence * 100).toFixed(0)}%</p>
                </div>
              )}
            </div>
          </DialogContent>
        </Dialog>
      </CardContent>
    </Card>
  )
}
