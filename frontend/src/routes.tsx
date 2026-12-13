import { createBrowserRouter, Navigate, Outlet } from 'react-router'
import { Login, Layout, NotFound } from './ui'
import { TodayPage, ProfilePage, LabsPage, ProgressPage } from './pages/Tracking'
import { WorkoutsPage, WorkoutPage, RoutinePage, EditRoutinePage } from './pages/Workouts'
// scaffold:imports

export const router = createBrowserRouter([{
  element: <Outlet />,
  children: [
    { path: '/session/new', element: <Login /> },
    { path: '/login', element: <Navigate to="/session/new" replace /> },
    {
      element: <Layout />,
      children: [
        { path: '/', element: <TodayPage /> },
        { path: '/perfil', element: <ProfilePage /> },
        { path: '/exames', element: <LabsPage /> },
        { path: '/evolucao', element: <ProgressPage /> },
        { path: '/workouts', element: <WorkoutsPage /> },
        { path: '/workouts/:id', element: <WorkoutPage /> },
        { path: '/rotina-semanal', element: <RoutinePage /> },
        { path: '/rotina-semanal/:weekday/edit', element: <EditRoutinePage /> },
        { path: '*', element: <NotFound /> },
        // scaffold:routes
      ],
    },
  ],
}])
