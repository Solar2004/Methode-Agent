"use client"

import * as React from "react"

import { NavMain } from "@/components/nav-main"
import { NavSecondary } from "@/components/nav-secondary"
import { NavUser } from "@/components/nav-user"
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar"

import {
  LayoutDashboard,
  Wallet,
  Heart,
  Apple,
  Target,
  BookOpen,
  MessageSquare,
  Settings,
  HelpCircle,
} from "lucide-react"

const data = {
  navMain: [
    { title: "Dashboard", url: "/dashboard", icon: <LayoutDashboard /> },
    { title: "Chat", url: "/chat", icon: <MessageSquare /> },
    { title: "Economy", url: "/economy", icon: <Wallet /> },
    { title: "Medical", url: "/medical", icon: <Heart /> },
    { title: "Diet", url: "/diet", icon: <Apple /> },
    { title: "Objectives", url: "/objectives", icon: <Target /> },
    { title: "Study", url: "/study", icon: <BookOpen /> },
  ],
  navSecondary: [
    { title: "Settings", url: "/profile", icon: <Settings /> },
    { title: "Help", url: "#", icon: <HelpCircle /> },
  ],
}

export function AppSidebar({ ...props }: React.ComponentProps<typeof Sidebar>) {
  return (
    <Sidebar collapsible="offcanvas" {...props}>
      <SidebarHeader>
        <a href="/dashboard" className="flex items-center gap-2 px-4 py-2">
          <span className="text-lg font-bold">Methode</span>
        </a>
      </SidebarHeader>
      <SidebarContent>
        <NavMain items={data.navMain} />
        <NavSecondary items={data.navSecondary} className="mt-auto" />
      </SidebarContent>
      <SidebarFooter>
        <NavUser />
      </SidebarFooter>
    </Sidebar>
  )
}
