import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { Toaster } from "@/components/ui/sonner"
import type { Fixtures } from "@/fixtures"

// shadcn/ui's Toaster takes its theme from next-themes, which an app sets up
// with a ThemeProvider; this page has none, so pass the page's theme along.
const theme = () =>
  document.documentElement.classList.contains("dark") ? "dark" : "light"

const fixtures = {
  default: () => (
    <>
      <Button
        variant="outline"
        onClick={() =>
          toast("Event has been created", {
            description: "Sunday, December 03, 2023 at 9:00 AM",
            action: {
              label: "Undo",
              onClick: () => {},
            },
          })
        }
      >
        Show Toast
      </Button>
      <Toaster theme={theme()} />
    </>
  ),
  "auto-dismiss": () => (
    <>
      <Button variant="outline" onClick={() => toast("Event has been created")}>
        Show Toast
      </Button>
      <Toaster theme={theme()} />
    </>
  ),
  types: () => (
    <>
      <div className="flex gap-2">
        <Button
          variant="outline"
          onClick={() => toast.success("Event has been created")}
        >
          Success
        </Button>
        <Button
          variant="outline"
          onClick={() => toast.error("Event has not been created")}
        >
          Error
        </Button>
      </div>
      <Toaster theme={theme()} />
    </>
  ),
} satisfies Fixtures

export default {
  ...fixtures,
  keyboard: fixtures["default"],
  "tab-in": fixtures["default"],
} satisfies Fixtures
