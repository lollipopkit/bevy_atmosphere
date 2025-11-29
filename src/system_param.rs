//! Provides system params for easy reading/modifying of [`Atmospheric`] models.

use std::{marker::PhantomData, ops::{Deref, DerefMut}};

use bevy::{
    ecs::{
        component::Tick,
        query::FilteredAccessSet,
        system::{SystemMeta, SystemParam},
        world::unsafe_world_cell::UnsafeWorldCell,
    },
    prelude::*,
};

use crate::{model::Atmospheric, prelude::AtmosphereModel};

/// Accessor for reading from an [`Atmospheric`] model.
pub struct Atmosphere<'w, T: Atmospheric> {
    model: Res<'w, AtmosphereModel>,
    _marker: PhantomData<T>,
}

impl<T: Atmospheric> Deref for Atmosphere<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self
            .model
            .to_ref::<T>()
            .expect("Wrong type of `Atmospheric` model found")
    }
}

unsafe impl<T: Atmospheric> SystemParam for Atmosphere<'_, T> {
    type State = <Res<'static, AtmosphereModel> as SystemParam>::State;
    type Item<'world, 'state> = Atmosphere<'world, T>;

    fn init_state(world: &mut World) -> Self::State {
        <Res<'static, AtmosphereModel> as SystemParam>::init_state(world)
    }

    fn init_access(
        state: &Self::State,
        system_meta: &mut SystemMeta,
        component_access_set: &mut FilteredAccessSet,
        world: &mut World,
    ) {
        <Res<'static, AtmosphereModel> as SystemParam>::init_access(
            state,
            system_meta,
            component_access_set,
            world,
        );
    }

    #[inline]
    unsafe fn get_param<'world, 'state>(
        state: &'state mut Self::State,
        system_meta: &SystemMeta,
        world: UnsafeWorldCell<'world>,
        change_tick: Tick,
    ) -> Self::Item<'world, 'state> {
        let model = <Res<'static, AtmosphereModel> as SystemParam>::get_param(
            state,
            system_meta,
            world,
            change_tick,
        );
        Atmosphere {
            model,
            _marker: PhantomData,
        }
    }
}

/// Accessor for writing to an [`Atmospheric`] model.
pub struct AtmosphereMut<'w, T: Atmospheric> {
    model: ResMut<'w, AtmosphereModel>,
    _marker: PhantomData<T>,
}

impl<T: Atmospheric> Deref for AtmosphereMut<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self
            .model
            .to_ref::<T>()
            .expect("Wrong type of `Atmospheric` model found")
    }
}

impl<T: Atmospheric> DerefMut for AtmosphereMut<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self
            .model
            .to_mut::<T>()
            .expect("Wrong type of `Atmospheric` model found")
    }
}

unsafe impl<T: Atmospheric> SystemParam for AtmosphereMut<'_, T> {
    type State = <ResMut<'static, AtmosphereModel> as SystemParam>::State;
    type Item<'world, 'state> = AtmosphereMut<'world, T>;

    fn init_state(world: &mut World) -> Self::State {
        <ResMut<'static, AtmosphereModel> as SystemParam>::init_state(world)
    }

    fn init_access(
        state: &Self::State,
        system_meta: &mut SystemMeta,
        component_access_set: &mut FilteredAccessSet,
        world: &mut World,
    ) {
        <ResMut<'static, AtmosphereModel> as SystemParam>::init_access(
            state,
            system_meta,
            component_access_set,
            world,
        );
    }

    #[inline]
    unsafe fn get_param<'world, 'state>(
        state: &'state mut Self::State,
        system_meta: &SystemMeta,
        world: UnsafeWorldCell<'world>,
        change_tick: Tick,
    ) -> Self::Item<'world, 'state> {
        let model = <ResMut<'static, AtmosphereModel> as SystemParam>::get_param(
            state,
            system_meta,
            world,
            change_tick,
        );
        AtmosphereMut {
            model,
            _marker: PhantomData,
        }
    }
}
