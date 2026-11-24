package fr.k4zoku.kzclient;

import net.fabricmc.api.ClientModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class KzClientMod implements ClientModInitializer {
    public static final Logger LOGGER = LoggerFactory.getLogger("KZ-Client");

    @Override
    public void onInitializeClient() {
        LOGGER.info("[KZ-Luncher] Mod compagnon K4ZOKU v2.0 initialisé (RShift pour ouvrir le menu client).");
    }
}
