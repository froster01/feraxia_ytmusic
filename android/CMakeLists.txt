# This builds nothing. It puts the prebuilt libraries where Gradle packages
# them from, and it is CMake rather than Gradle because downloading and
# unpacking an archive the same way on Windows, macOS and Linux is awkward in
# Groovy.
#
# The archive is taken as found: `tool/build-android.ps1` writes one here when
# you are working on the plugin, and only when there is none does this reach
# for the matching release. So a local build is never silently replaced by a
# published one.
set(LibraryVersion "feraxia_ytmusic-v0.1.0") # generated; do not edit
set(PROJECT_NAME "feraxia_ytmusic")

cmake_minimum_required(VERSION 3.10)

project(${PROJECT_NAME})

set(LibRoot "${CMAKE_CURRENT_SOURCE_DIR}/src/main/jniLibs")
set(ArchivePath "${CMAKE_CURRENT_SOURCE_DIR}/${LibraryVersion}.tar.gz")

if(NOT EXISTS ${ArchivePath})
  file(DOWNLOAD
    "https://github.com/froster01/feraxia_ytmusic/releases/download/${LibraryVersion}/android.tar.gz"
    ${ArchivePath}
    TLS_VERIFY ON
  )
endif()

file(REMOVE_RECURSE ${LibRoot})
file(MAKE_DIRECTORY ${LibRoot})
execute_process(
  COMMAND ${CMAKE_COMMAND} -E tar xzf ${ArchivePath}
  WORKING_DIRECTORY ${LibRoot}
)
