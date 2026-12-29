package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.Camera;
import net.minecraft.world.entity.Entity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

@Mixin(Camera.class)
public abstract class CameraMixin {
    @Redirect(
        method = "setup",
        at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/Entity;getViewYRot(F)F")
    )
    private float kz$freelookYaw(Entity entity, float partialTick) {
        if (KzState.INSTANCE.freelookHeld) {
            return KzState.INSTANCE.freelookYaw;
        }
        return entity.getViewYRot(partialTick);
    }

    @Redirect(
        method = "setup",
        at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/Entity;getViewXRot(F)F")
    )
    private float kz$freelookPitch(Entity entity, float partialTick) {
        if (KzState.INSTANCE.freelookHeld) {
            return KzState.INSTANCE.freelookPitch;
        }
        return entity.getViewXRot(partialTick);
    }
}
