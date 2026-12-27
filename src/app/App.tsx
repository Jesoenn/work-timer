import { HashRouter, Route, Routes } from "react-router";
import { AppLayout } from "@/app/AppLayout";
import { ClockPage } from "@/pages/ClockPage";
import { CompaniesPage } from "@/pages/CompaniesPage";
import { HistoryPage } from "@/pages/HistoryPage";

export default function App() {
  return (
    <HashRouter>
      <Routes>
        <Route element={<AppLayout />}>
          <Route path="/" element={<ClockPage />} />
          <Route path="/history" element={<HistoryPage />} />
          <Route path="/companies" element={<CompaniesPage />} />
        </Route>
      </Routes>
    </HashRouter>
  );
}
