package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.GuiMessageTag;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.ChatComponent;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.MessageSignature;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import java.util.Locale;

@Mixin(ChatComponent.class)
public abstract class ChatComponentMixin {
    @Unique
    private static final String[] KZ_GG_TRIGGERS = {
        "1st killer -",
        "reward summary",
        "you won!",
        "victory!",
        "has won the game",
        "winner -",
        "partie terminée",
        "partie terminee",
        "victoire !",
        "a gagné la partie",
        "a gagne la partie"
    };

    @Unique
    private long kz$lastAutoGgMs = 0L;

    @Inject(
        method = "addMessage(Lnet/minecraft/network/chat/Component;Lnet/minecraft/network/chat/MessageSignature;Lnet/minecraft/client/GuiMessageTag;)V",
        at = @At("HEAD")
    )
    private void kz$onChatMessage(Component message, MessageSignature signature, GuiMessageTag tag, CallbackInfo ci) {
        if (!KzState.INSTANCE.modAutoGg || message == null) {
            return;
        }
        Minecraft mc = Minecraft.getInstance();
        if (mc.player == null || mc.getConnection() == null || mc.getSingleplayerServer() != null) {
            return;
        }
        String raw = message.getString();
        if (raw == null || raw.isBlank() || raw.contains(":")) {
            return;
        }
        String low = raw.toLowerCase(Locale.ROOT);
        for (String trigger : KZ_GG_TRIGGERS) {
            if (low.contains(trigger)) {
                long now = System.currentTimeMillis();
                if (now - kz$lastAutoGgMs >= 15_000L) {
                    kz$lastAutoGgMs = now;
                    mc.getConnection().sendChat("gg");
                }
                return;
            }
        }
    }
}
