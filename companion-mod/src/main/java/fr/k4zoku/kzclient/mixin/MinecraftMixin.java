package fr.k4zoku.kzclient.mixin;

import com.mojang.blaze3d.platform.InputConstants;
import fr.k4zoku.kzclient.KzClientScreen;
import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.Minecraft;
import org.lwjgl.glfw.GLFW;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Minecraft.class)
public abstract class MinecraftMixin {
    @Unique
    private boolean kz$rshiftWasDown = false;

    @Inject(method = "tick", at = @At("TAIL"))
    private void kz$onTick(CallbackInfo ci) {
        Minecraft mc = (Minecraft) (Object) this;
        KzState.INSTANCE.onClientTick();

        if (mc.player != null && KzState.INSTANCE.modToggleSprint && mc.options.keyUp.isDown()
            && !mc.player.isShiftKeyDown() && !mc.player.horizontalCollision) {
            mc.player.setSprinting(true);
        }

        if (mc.getWindow() != null) {
            boolean down = InputConstants.isKeyDown(mc.getWindow().getWindow(), GLFW.GLFW_KEY_RIGHT_SHIFT);
            if (down && !kz$rshiftWasDown && mc.screen == null) {
                mc.setScreen(new KzClientScreen(null, 0));
            }
            kz$rshiftWasDown = down;
        }
    }
}
