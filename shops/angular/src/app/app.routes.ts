import { Routes } from '@angular/router';

import { authGuard } from './core/auth.guard';

export const routes: Routes = [
  {
    path: '',
    loadComponent: () => import('./shell/shop-shell').then((m) => m.ShopShell),
    children: [
      {
        path: '',
        loadComponent: () => import('./pages/home/home-page').then((m) => m.HomePage),
      },
      {
        path: 'listings/:id',
        loadComponent: () =>
          import('./pages/listing-detail/listing-detail-page').then((m) => m.ListingDetailPage),
      },
      {
        path: 'login',
        loadComponent: () => import('./pages/login/login-page').then((m) => m.LoginPage),
      },
      {
        path: 'register',
        loadComponent: () => import('./pages/register/register-page').then((m) => m.RegisterPage),
      },
      {
        path: 'my-listings',
        canActivate: [authGuard],
        loadComponent: () =>
          import('./pages/my-listings/my-listings-page').then((m) => m.MyListingsPage),
      },
      {
        path: 'my-listings/new',
        canActivate: [authGuard],
        loadComponent: () =>
          import('./pages/my-listings/listing-edit-page').then((m) => m.ListingEditPage),
      },
      {
        path: 'my-listings/:id/edit',
        canActivate: [authGuard],
        loadComponent: () =>
          import('./pages/my-listings/listing-edit-page').then((m) => m.ListingEditPage),
      },
    ],
  },
  { path: '**', redirectTo: '' },
];
